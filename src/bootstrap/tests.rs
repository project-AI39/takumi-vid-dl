use super::*;
use crate::net::DownloadedFile;
use crate::progress::{EventShape, EventSink, ProgressEvent, ResultKey, StageStatus};
use crate::state::State;
use crate::versions::{Tool, VersionLine};
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum ScriptOutcome {
    Done,
    Skipped,
    Failed,
}

impl ScriptOutcome {
    fn result(self, stage: Stage) -> Result<Outcome> {
        match self {
            Self::Done => Ok(Outcome::Done),
            Self::Skipped => Ok(Outcome::Skipped),
            Self::Failed => Err(anyhow::anyhow!("scripted failure at {}", stage.label())),
        }
    }
}

/// テスト用の context 初期化。`()` は何もしない既定値。
trait SetupContext {
    fn apply(&self, ctx: &mut BootstrapContext);
}

impl SetupContext for () {
    fn apply(&self, _ctx: &mut BootstrapContext) {}
}

impl<F> SetupContext for F
where
    F: Fn(&mut BootstrapContext),
{
    fn apply(&self, ctx: &mut BootstrapContext) {
        self(ctx);
    }
}

/// 段階を実際に実行せず、注入された結果だけを返すテスト用 runner。
struct ScriptedRunner<S, F> {
    script: F,
    setup: S,
    setup_done: Cell<bool>,
    calls: RefCell<Vec<Stage>>,
}

impl<S, F> ScriptedRunner<S, F>
where
    S: SetupContext,
    F: Fn(Stage) -> Result<Outcome>,
{
    fn with_setup(script: F, setup: S) -> Self {
        Self {
            script,
            setup,
            setup_done: Cell::new(false),
            calls: RefCell::new(Vec::new()),
        }
    }
}

impl<S, F> StageRunner for ScriptedRunner<S, F>
where
    S: SetupContext,
    F: Fn(Stage) -> Result<Outcome>,
{
    fn run<'a>(
        &'a self,
        stage: Stage,
        _plan: &'a BootstrapPlan,
        ctx: &'a mut BootstrapContext,
        _now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        async move {
            if !self.setup_done.replace(true) {
                self.setup.apply(ctx);
            }
            self.calls.borrow_mut().push(stage);
            (self.script)(stage)
        }
    }
}

/// テスト用の workspace を保持し、panic を含む終了時に必ずルートを削除する。
struct TestRoot(Workspace);

impl TestRoot {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "bootstrap-outcome-matrix-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        Self(workspace::discover(&root, platform::detect().unwrap()).unwrap())
    }

    fn workspace(&self) -> &Workspace {
        &self.0
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0.root);
    }
}

fn decode(code: u32) -> [ScriptOutcome; 8] {
    let mut rest = code;
    let mut script = [ScriptOutcome::Done; 8];
    for slot in script.iter_mut() {
        *slot = match rest % 3 {
            0 => ScriptOutcome::Done,
            1 => ScriptOutcome::Skipped,
            _ => ScriptOutcome::Failed,
        };
        rest /= 3;
    }
    assert_eq!(rest, 0, "code is outside 0..3^8");
    script
}

fn encode(script: &[ScriptOutcome; 8]) -> u32 {
    let mut code = 0u32;
    for outcome in script.iter().rev() {
        let digit = match outcome {
            ScriptOutcome::Done => 0,
            ScriptOutcome::Skipped => 1,
            ScriptOutcome::Failed => 2,
        };
        code = code * 3 + digit;
    }
    code
}

fn describe(script: &[ScriptOutcome; 8]) -> String {
    script
        .iter()
        .map(|outcome| match outcome {
            ScriptOutcome::Done => 'D',
            ScriptOutcome::Skipped => 'S',
            ScriptOutcome::Failed => 'F',
        })
        .collect()
}

#[derive(Debug, PartialEq)]
struct Expected {
    statuses: Vec<StageStatus>,
    calls: Vec<Stage>,
    resolved: usize,
    skipped: usize,
    has_error: bool,
    error_message: Option<String>,
}

fn expected_from_script(script: &[ScriptOutcome; 8]) -> Expected {
    let first_error = script
        .iter()
        .position(|outcome| *outcome == ScriptOutcome::Failed);
    let mut statuses = Vec::new();
    let mut calls = Vec::new();
    let mut skipped = 0usize;
    for (index, outcome) in script.iter().enumerate() {
        let status = match first_error {
            Some(k) if index > k => StageStatus::Aborted,
            Some(k) if index == k => {
                StageStatus::Failed(format!("scripted failure at {}", Stage::ALL[index].label()))
            }
            _ => match outcome {
                ScriptOutcome::Done => StageStatus::Success,
                ScriptOutcome::Skipped => {
                    skipped += 1;
                    StageStatus::Skipped
                }
                ScriptOutcome::Failed => unreachable!("first error is handled above"),
            },
        };
        statuses.push(status);
        if first_error.map_or(true, |k| index <= k) {
            calls.push(Stage::ALL[index]);
        }
    }
    let error_message =
        first_error.map(|k| format!("scripted failure at {}", Stage::ALL[k].label()));
    Expected {
        statuses,
        calls,
        resolved: first_error.unwrap_or(8),
        skipped,
        has_error: error_message.is_some(),
        error_message,
    }
}

fn expected_from_codes(codes: [&str; 8]) -> Expected {
    let first_fail = codes.iter().position(|code| *code == "fail");
    for (index, code) in codes.iter().enumerate() {
        match first_fail {
            Some(k) if index < k => assert!(
                *code == "ok" || *code == "skip",
                "code before failure must be ok or skip: {code}"
            ),
            Some(k) if index == k => assert_eq!(*code, "fail", "failure code must be fail"),
            Some(_) => assert_eq!(*code, "halt", "code after failure must be halt"),
            None => assert!(
                *code == "ok" || *code == "skip",
                "code without failure must be ok or skip: {code}"
            ),
        }
    }
    let statuses = codes
        .iter()
        .enumerate()
        .map(|(index, code)| match *code {
            "ok" => StageStatus::Success,
            "skip" => StageStatus::Skipped,
            "halt" => StageStatus::Aborted,
            "fail" => {
                StageStatus::Failed(format!("scripted failure at {}", Stage::ALL[index].label()))
            }
            other => panic!("unknown status code: {other}"),
        })
        .collect::<Vec<_>>();
    let calls = codes
        .iter()
        .enumerate()
        .take_while(|(_, code)| **code != "halt")
        .map(|(index, _)| Stage::ALL[index])
        .collect::<Vec<_>>();
    let resolved = statuses
        .iter()
        .filter(|status| matches!(status, StageStatus::Success | StageStatus::Skipped))
        .count();
    let skipped = statuses
        .iter()
        .filter(|status| **status == StageStatus::Skipped)
        .count();
    let error_message = statuses.iter().find_map(|status| match status {
        StageStatus::Failed(message) => Some(message.clone()),
        _ => None,
    });
    Expected {
        statuses,
        calls,
        resolved,
        skipped,
        has_error: error_message.is_some(),
        error_message,
    }
}

/// cleanup 検証用に注入する3種類の一時成果物。
#[derive(Clone)]
struct InjectedArtifacts {
    zip: std::path::PathBuf,
    ytdlp: std::path::PathBuf,
    stage_dir: std::path::PathBuf,
}

impl InjectedArtifacts {
    fn new(workspace: &Workspace) -> Self {
        Self {
            zip: workspace.temp_root.join("injected-runtime.zip"),
            ytdlp: workspace.temp_root.join("injected-yt-dlp.exe"),
            stage_dir: workspace.temp_root.join("injected-stage"),
        }
    }

    fn setup(&self) -> impl Fn(&mut BootstrapContext) + '_ {
        let this = self.clone();
        move |ctx| {
            std::fs::create_dir_all(&this.stage_dir).unwrap();
            std::fs::write(&this.zip, b"zip").unwrap();
            std::fs::write(&this.ytdlp, b"exe").unwrap();
            ctx.runtime_archive = Some(DownloadedFile {
                path: this.zip.clone(),
                name: "injected-runtime.zip".into(),
                sha256: "00".into(),
            });
            ctx.ytdlp_artifact = Some(DownloadedFile {
                path: this.ytdlp.clone(),
                name: "injected-yt-dlp.exe".into(),
                sha256: "00".into(),
            });
            ctx.runtime_stage_dir = Some(this.stage_dir.clone());
        }
    }

    fn assert_removed(&self) {
        assert!(!self.zip.exists(), "runtime ZIP must be removed");
        assert!(!self.ytdlp.exists(), "yt-dlp artifact must be removed");
        assert!(!self.stage_dir.exists(), "stage directory must be removed");
    }
}

/// イベントを記録しつつ watch へ適用する sink。旧 state 検証と新 event 検証を同時に走らせる。
struct TestSink<'a> {
    watch: &'a watch::Sender<ProgressState>,
    events: RefCell<Vec<ProgressEvent>>,
}

impl EventSink for TestSink<'_> {
    fn emit(&self, event: ProgressEvent) {
        self.events.borrow_mut().push(event.clone());
        self.watch.emit(event);
    }
}

fn failure_message(stage: Stage) -> String {
    format!("scripted failure at {}", stage.label())
}

/// 入力スクリプトだけから期待イベント列を導く。production の状態機械を参照しない。
fn expected_shapes(script: &[ScriptOutcome; 8]) -> Vec<EventShape> {
    let first_fail = script
        .iter()
        .position(|outcome| *outcome == ScriptOutcome::Failed);
    let mut shapes = vec![EventShape::PhaseStarted(Phase::Bootstrap)];
    let limit = first_fail.unwrap_or(8);
    for index in 0..limit {
        let stage = Stage::ALL[index];
        shapes.push(EventShape::StepStarted(stage));
        let completion = match script[index] {
            ScriptOutcome::Done => Completion::Success,
            ScriptOutcome::Skipped => Completion::Skipped,
            ScriptOutcome::Failed => unreachable!(),
        };
        shapes.push(EventShape::StepCompleted(stage, completion));
    }
    match first_fail {
        Some(index) => {
            let stage = Stage::ALL[index];
            let message = failure_message(stage);
            shapes.push(EventShape::StepStarted(stage));
            shapes.push(EventShape::StepCompleted(
                stage,
                Completion::Failed(message.clone()),
            ));
            shapes.push(EventShape::Failed(Phase::Bootstrap, message));
            for rest in Stage::ALL.iter().skip(index + 1) {
                shapes.push(EventShape::StepCompleted(*rest, Completion::Aborted));
            }
            shapes.push(EventShape::Finished);
        }
        None => {
            shapes.push(EventShape::PhaseCompleted(Phase::Bootstrap));
            shapes.push(EventShape::Finished);
        }
    }
    shapes
}

fn assert_laws(script: &[ScriptOutcome; 8], events: &[ProgressEvent], context: &str) {
    let expected = expected_shapes(script);
    let non_rows = |shapes: &[EventShape]| -> Vec<EventShape> {
        shapes
            .iter()
            .filter(|shape| !matches!(shape, EventShape::ResultRow(_)))
            .cloned()
            .collect()
    };
    let actual: Vec<EventShape> = events.iter().map(ProgressEvent::shape).collect();
    assert_eq!(
        non_rows(&actual),
        non_rows(&expected),
        "{context}: event sequence"
    );
    let keys: Vec<ResultKey> = events
        .iter()
        .filter_map(|event| match event {
            ProgressEvent::ResultRow { row } => Some(row.key),
            _ => None,
        })
        .collect();
    for required in [ResultKey::Platform, ResultKey::RuntimeDirectory] {
        assert!(keys.contains(&required), "{context}: missing result row");
    }
}

async fn run_script(
    client: &reqwest::Client,
    script: [ScriptOutcome; 8],
    workspace: &Workspace,
    state: &State,
) -> (ProgressState, Vec<Stage>, Result<Vec<String>>) {
    run_script_with_setup(client, script, workspace, state, ()).await
}

async fn run_script_with_setup<S>(
    client: &reqwest::Client,
    script: [ScriptOutcome; 8],
    workspace: &Workspace,
    state: &State,
    setup: S,
) -> (ProgressState, Vec<Stage>, Result<Vec<String>>)
where
    S: SetupContext,
{
    let runner = ScriptedRunner::with_setup(
        move |stage| {
            let index = Stage::ALL
                .iter()
                .position(|candidate| *candidate == stage)
                .expect("stage must be registered");
            script[index].result(stage)
        },
        setup,
    );
    let (tx, rx) = watch::channel(ProgressState::default());
    let sink = TestSink {
        watch: &tx,
        events: RefCell::new(Vec::new()),
    };
    let result = orchestrate_with(
        &sink,
        workspace.clone(),
        state.clone(),
        client.clone(),
        &runner,
    )
    .await;
    let context = format!("case [{}]", describe(&script));
    assert_laws(&script, &sink.events.into_inner(), &context);
    let final_state = rx.borrow().clone();
    if let Ok(lines) = &result {
        let published: Vec<String> = final_state
            .result
            .as_ref()
            .expect("successful run must publish a result")
            .rows
            .iter()
            .map(ResultRow::cli_line)
            .collect();
        assert_eq!(
            &published, lines,
            "returned lines must match published result"
        );
    }
    (final_state, runner.calls.into_inner(), result)
}

fn assert_state(actual: &ProgressState, calls: &[Stage], expected: &Expected, context: &str) {
    let statuses = actual
        .stages
        .iter()
        .map(|(_, status)| status.clone())
        .collect::<Vec<_>>();
    let ids = actual
        .stages
        .iter()
        .map(|(stage, _)| *stage)
        .collect::<Vec<_>>();
    assert_eq!(ids, Stage::ALL.to_vec(), "{context}: stage ids");
    assert_eq!(statuses, expected.statuses, "{context}: statuses");
    assert_eq!(calls, expected.calls.as_slice(), "{context}: calls");
    assert_eq!(actual.resolved(), expected.resolved, "{context}: resolved");
    assert_eq!(actual.skipped(), expected.skipped, "{context}: skipped");
    assert!(actual.finished, "{context}: finished");
    assert_eq!(
        actual.error.as_deref(),
        expected.error_message.as_deref(),
        "{context}: error"
    );
    let result = actual
        .result
        .as_ref()
        .unwrap_or_else(|| panic!("{context}: result must exist"));
    assert!(result.rows.len() >= 2, "{context}: result rows");
    assert!(result.rows[0].cli_line().starts_with("platform: "));
    assert!(result.rows[1].cli_line().starts_with("runtime directory: "));
}

#[test]
fn decodes_all_codes_uniquely() {
    let total = 3u32.pow(8);
    let mut seen = std::collections::HashSet::new();
    for code in 0..total {
        let script = decode(code);
        assert!(seen.insert(script), "duplicate script for code {code}");
        assert_eq!(encode(&script), code, "round trip for code {code}");
    }
    assert_eq!(seen.len(), 6561);
    assert!(decode(0).iter().all(|o| *o == ScriptOutcome::Done));
    assert!(decode(total - 1)
        .iter()
        .all(|o| *o == ScriptOutcome::Failed));
}

#[test]
#[should_panic(expected = "code before failure must be ok or skip")]
fn rejects_malformed_expected_codes() {
    expected_from_codes(["ok", "halt", "fail", "halt", "halt", "halt", "halt", "halt"]);
}

#[tokio::test]
async fn scripted_runner_runs_without_io() {
    let root = TestRoot::new("scripted");
    let workspace = root.workspace();
    let client = net::client();
    let (actual, calls, result) = run_script(
        &client,
        [ScriptOutcome::Done; 8],
        &workspace,
        &State::default(),
    )
    .await;
    assert!(result.is_ok());
    assert_eq!(calls, Stage::ALL.to_vec());
    assert_eq!(actual.resolved(), 8);
    assert_eq!(
        std::fs::read_dir(&workspace.temp_root).unwrap().count(),
        0,
        "temporary directory must stay empty"
    );
}

#[tokio::test]
async fn cleanup_runs_on_success_and_failure() {
    let root = TestRoot::new("cleanup-orchestrator");
    let workspace = root.workspace();
    let client = net::client();
    let artifacts = InjectedArtifacts::new(workspace);

    let (actual, _, result) = run_script_with_setup(
        &client,
        [ScriptOutcome::Done; 8],
        workspace,
        &State::default(),
        artifacts.setup(),
    )
    .await;
    artifacts.assert_removed();
    assert!(result.is_ok());
    assert!(actual.finished);

    let mut failure = [ScriptOutcome::Done; 8];
    failure[4] = ScriptOutcome::Failed;
    let (actual, _, result) = run_script_with_setup(
        &client,
        failure,
        workspace,
        &State::default(),
        artifacts.setup(),
    )
    .await;
    artifacts.assert_removed();
    assert!(result.is_err());
    assert!(actual.finished);
    assert!(actual.error.is_some());
    assert_eq!(
        std::fs::read_dir(&workspace.temp_root).unwrap().count(),
        0,
        "temporary directory must stay empty"
    );
}

#[tokio::test]
async fn version_line_is_kept_on_failure() {
    let root = TestRoot::new("version-line");
    let workspace = root.workspace();
    let client = net::client();
    let mut script = [ScriptOutcome::Done; 8];
    script[7] = ScriptOutcome::Failed;

    let setup = |ctx: &mut BootstrapContext| {
        ctx.versions = Some(vec![VersionLine {
            tool: Tool::Node,
            text: "v99.9.9".into(),
        }]);
    };
    let (actual, _, result) =
        run_script_with_setup(&client, script, workspace, &State::default(), setup).await;

    assert!(result.is_err());
    let rows = &actual.result.as_ref().unwrap().rows;
    assert!(
        rows.iter().any(|row| row.cli_line() == "Node.js: v99.9.9"),
        "published result must keep the version row: {rows:?}"
    );
}

#[tokio::test]
async fn stages_publish_running_then_terminal() {
    let root = TestRoot::new("transitions");
    let workspace = root.workspace();
    let client = net::client();
    let mut script = [ScriptOutcome::Done; 8];
    script[2] = ScriptOutcome::Failed;

    let runner = ScriptedRunner::with_setup(
        move |stage| {
            let index = Stage::ALL
                .iter()
                .position(|candidate| *candidate == stage)
                .expect("stage must be registered");
            script[index].result(stage)
        },
        (),
    );
    let (tx, _rx) = watch::channel(ProgressState::default());
    let sink = TestSink {
        watch: &tx,
        events: RefCell::new(Vec::new()),
    };
    let _ = orchestrate_with(
        &sink,
        workspace.clone(),
        State::default(),
        client.clone(),
        &runner,
    )
    .await;
    let events = sink.events.into_inner();

    for (index, stage) in Stage::ALL.iter().enumerate().take(3) {
        let starts = events
            .iter()
            .filter(
                |event| matches!(event, ProgressEvent::StepStarted { stage: s, .. } if s == stage),
            )
            .count();
        let terminals = events
            .iter()
            .filter(|event| matches!(event, ProgressEvent::StepCompleted { stage: s, .. } if s == stage))
            .count();
        assert_eq!(starts, 1, "stage {index} started exactly once");
        assert_eq!(terminals, 1, "stage {index} terminal exactly once");
        let start = events
            .iter()
            .position(
                |event| matches!(event, ProgressEvent::StepStarted { stage: s, .. } if s == stage),
            )
            .unwrap();
        let terminal = events
            .iter()
            .position(|event| matches!(event, ProgressEvent::StepCompleted { stage: s, .. } if s == stage))
            .unwrap();
        assert!(start < terminal, "stage {index}: start precedes terminal");
    }
    assert!(!events.iter().any(
        |event| matches!(event, ProgressEvent::StepStarted { stage, .. } if *stage == Stage::ALL[3])
    ), "no stage starts after failure");
}

#[tokio::test]
async fn twenty_four_named_cases() {
    let root = TestRoot::new("named");
    let workspace = root.workspace();
    let client = net::client();
    let state = State::default();

    // (対象段階, その段階の結果, 期待ステータス8個, 呼ばれる段階数, 完了数, スキップ数, エラー有無)
    let cases: Vec<(usize, ScriptOutcome, [&str; 8], usize, usize, usize, bool)> = vec![
        (
            0,
            ScriptOutcome::Skipped,
            ["skip", "ok", "ok", "ok", "ok", "ok", "ok", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            0,
            ScriptOutcome::Failed,
            [
                "fail", "halt", "halt", "halt", "halt", "halt", "halt", "halt",
            ],
            1,
            0,
            0,
            true,
        ),
        (
            1,
            ScriptOutcome::Skipped,
            ["ok", "skip", "ok", "ok", "ok", "ok", "ok", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            1,
            ScriptOutcome::Failed,
            ["ok", "fail", "halt", "halt", "halt", "halt", "halt", "halt"],
            2,
            1,
            0,
            true,
        ),
        (
            2,
            ScriptOutcome::Skipped,
            ["ok", "ok", "skip", "ok", "ok", "ok", "ok", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            2,
            ScriptOutcome::Failed,
            ["ok", "ok", "fail", "halt", "halt", "halt", "halt", "halt"],
            3,
            2,
            0,
            true,
        ),
        (
            3,
            ScriptOutcome::Skipped,
            ["ok", "ok", "ok", "skip", "ok", "ok", "ok", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            3,
            ScriptOutcome::Failed,
            ["ok", "ok", "ok", "fail", "halt", "halt", "halt", "halt"],
            4,
            3,
            0,
            true,
        ),
        (
            4,
            ScriptOutcome::Skipped,
            ["ok", "ok", "ok", "ok", "skip", "ok", "ok", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            4,
            ScriptOutcome::Failed,
            ["ok", "ok", "ok", "ok", "fail", "halt", "halt", "halt"],
            5,
            4,
            0,
            true,
        ),
        (
            5,
            ScriptOutcome::Skipped,
            ["ok", "ok", "ok", "ok", "ok", "skip", "ok", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            5,
            ScriptOutcome::Failed,
            ["ok", "ok", "ok", "ok", "ok", "fail", "halt", "halt"],
            6,
            5,
            0,
            true,
        ),
        (
            6,
            ScriptOutcome::Skipped,
            ["ok", "ok", "ok", "ok", "ok", "ok", "skip", "ok"],
            8,
            8,
            1,
            false,
        ),
        (
            6,
            ScriptOutcome::Failed,
            ["ok", "ok", "ok", "ok", "ok", "ok", "fail", "halt"],
            7,
            6,
            0,
            true,
        ),
        (
            7,
            ScriptOutcome::Skipped,
            ["ok", "ok", "ok", "ok", "ok", "ok", "ok", "skip"],
            8,
            8,
            1,
            false,
        ),
        (
            7,
            ScriptOutcome::Failed,
            ["ok", "ok", "ok", "ok", "ok", "ok", "ok", "fail"],
            8,
            7,
            0,
            true,
        ),
    ];

    // (段階結果8個, 期待ステータス8個, 呼ばれる段階数, 完了数, スキップ数, エラー有無, 名前)
    const D: ScriptOutcome = ScriptOutcome::Done;
    const S: ScriptOutcome = ScriptOutcome::Skipped;
    const F: ScriptOutcome = ScriptOutcome::Failed;
    let mixed_cases: Vec<(
        [ScriptOutcome; 8],
        [&str; 8],
        usize,
        usize,
        usize,
        bool,
        &str,
    )> = vec![
        ([D; 8], ["ok"; 8], 8, 8, 0, false, "all done"),
        ([S; 8], ["skip"; 8], 8, 8, 8, false, "all skipped"),
        (
            [S, S, F, D, D, D, D, D],
            [
                "skip", "skip", "fail", "halt", "halt", "halt", "halt", "halt",
            ],
            3,
            2,
            2,
            true,
            "skips before failure",
        ),
        (
            [F, S, D, D, D, D, D, D],
            [
                "fail", "halt", "halt", "halt", "halt", "halt", "halt", "halt",
            ],
            1,
            0,
            0,
            true,
            "skip after failure",
        ),
        (
            [D, S, S, D, D, D, D, D],
            ["ok", "skip", "skip", "ok", "ok", "ok", "ok", "ok"],
            8,
            8,
            2,
            false,
            "two skips",
        ),
        (
            [S, S, S, S, F, D, D, D],
            [
                "skip", "skip", "skip", "skip", "fail", "halt", "halt", "halt",
            ],
            5,
            4,
            4,
            true,
            "four skips then failure",
        ),
        (
            [D, D, D, D, D, D, S, F],
            ["ok", "ok", "ok", "ok", "ok", "ok", "skip", "fail"],
            8,
            7,
            1,
            true,
            "skip just before failure",
        ),
        (
            [D, D, D, D, F, S, S, S],
            ["ok", "ok", "ok", "ok", "fail", "halt", "halt", "halt"],
            5,
            4,
            0,
            true,
            "skips after failure ignored",
        ),
    ];

    assert_eq!(cases.len() + mixed_cases.len(), 24);
    for (target, outcome, codes, call_count, resolved, skipped, has_error) in cases {
        let mut script = [ScriptOutcome::Done; 8];
        script[target] = outcome;
        let expected = expected_from_codes(codes);
        let context = format!("stage {} / {outcome:?}", Stage::ALL[target].label());
        assert_eq!(
            expected_from_script(&script),
            expected,
            "{context}: oracle agrees with hand-written expectation"
        );
        assert_eq!(expected.calls.len(), call_count, "{context}: call count");
        assert_eq!(expected.resolved, resolved, "{context}: resolved");
        assert_eq!(expected.skipped, skipped, "{context}: skipped");
        assert_eq!(expected.has_error, has_error, "{context}: error presence");

        let (actual, calls, result) = run_script(&client, script, &workspace, &state).await;
        assert_state(&actual, &calls, &expected, &context);
        assert_eq!(result.is_err(), has_error, "{context}: propagated result");
    }

    for (script, codes, call_count, resolved, skipped, has_error, name) in mixed_cases {
        let expected = expected_from_codes(codes);
        let context = format!("mixed / {name}");
        assert_eq!(
            expected_from_script(&script),
            expected,
            "{context}: oracle agrees with hand-written expectation"
        );
        assert_eq!(expected.calls.len(), call_count, "{context}: call count");
        assert_eq!(expected.resolved, resolved, "{context}: resolved");
        assert_eq!(expected.skipped, skipped, "{context}: skipped");
        assert_eq!(expected.has_error, has_error, "{context}: error presence");

        let (actual, calls, result) = run_script(&client, script, &workspace, &state).await;
        assert_state(&actual, &calls, &expected, &context);
        assert_eq!(result.is_err(), has_error, "{context}: propagated result");
    }
}

#[tokio::test]
async fn all_6561_outcome_scripts() {
    let root = TestRoot::new("exhaustive");
    let workspace = root.workspace();
    let client = net::client();
    let state = State::default();
    let total = 3u32.pow(8);
    let started = std::time::Instant::now();

    for code in 0..total {
        let script = decode(code);
        let expected = expected_from_script(&script);
        let (actual, calls, result) = run_script(&client, script, &workspace, &state).await;
        let context = format!("case {code} [{}]", describe(&script));
        assert_state(&actual, &calls, &expected, &context);
        assert_eq!(
            result.is_err(),
            expected.has_error,
            "{context}: propagated result"
        );
    }

    eprintln!("{total} cases finished in {:?}", started.elapsed());
    assert_eq!(
        std::fs::read_dir(&workspace.temp_root).unwrap().count(),
        0,
        "temporary directory must stay empty"
    );
    assert_eq!(total, 6561);
    let root_path = workspace.root.clone();
    drop(root);
    assert!(!root_path.exists(), "test root must be removed");
}

#[tokio::test]
async fn run_stage_emits_exactly_one_terminal_state() {
    let partial = ResultData::default();
    let (tx, mut rx) = watch::channel(ProgressState::default());
    run_stage(
        &tx,
        Stage::OsDetection,
        async { Ok(Outcome::Done) },
        partial.clone(),
    )
    .await
    .unwrap();
    let state = rx.borrow_and_update();
    assert_eq!(state.stages[0].1, StageStatus::Success);
    drop(state);

    let (tx2, mut rx2) = watch::channel(ProgressState::default());
    run_stage(
        &tx2,
        Stage::RuntimeDownload,
        async { Ok(Outcome::Skipped) },
        partial,
    )
    .await
    .unwrap();
    let state = rx2.borrow_and_update();
    assert_eq!(state.stages[1].1, StageStatus::Skipped);
}

#[tokio::test]
async fn run_stage_finishes_state_on_error() {
    let (tx, mut rx) = watch::channel(ProgressState::default());
    let result: Result<Outcome> = Err(anyhow!("boom"));
    let partial = ResultData {
        rows: vec![ResultRow {
            key: ResultKey::Platform,
            value: "windows-x64".into(),
        }],
        elapsed: std::time::Duration::from_millis(5),
    };
    assert!(
        run_stage(&tx, Stage::VersionCheck, async { result }, partial.clone())
            .await
            .is_err()
    );
    let state = rx.borrow_and_update();
    assert!(state.finished);
    assert!(state.error.as_deref().unwrap().contains("boom"));
    assert_eq!(state.result.as_ref().unwrap().rows, partial.rows);
    assert!(matches!(
        state.stages.last().unwrap().1,
        StageStatus::Failed(_)
    ));
}

#[tokio::test]
async fn failure_aborts_remaining_stages() {
    let (tx, mut rx) = watch::channel(ProgressState::default());
    let result: Result<Outcome> = Err(anyhow!("stop"));
    run_stage(
        &tx,
        Stage::RuntimeDownload,
        async { result },
        ResultData::default(),
    )
    .await
    .unwrap_err();
    let state = rx.borrow_and_update();
    assert!(matches!(state.stages[1].1, StageStatus::Failed(_)));
    for (index, (_, status)) in state.stages.iter().enumerate().skip(2) {
        assert_eq!(
            *status,
            StageStatus::Aborted,
            "stage {index} should be aborted"
        );
    }
    assert_eq!(state.resolved(), 0);
}

#[tokio::test]
async fn cleanup_removes_temporary_artifacts() {
    let root = TestRoot::new("cleanup-direct");
    let workspace = root.workspace();
    let artifacts = InjectedArtifacts::new(workspace);

    let mut ctx = BootstrapContext::new(State::default(), workspace.clone(), net::client());
    artifacts.setup()(&mut ctx);
    cleanup(&ctx).await;
    artifacts.assert_removed();
}

#[test]
fn plan_is_computed_from_state_once() {
    let now = OffsetDateTime::now_utc();
    let mut state = State::default();
    let plan = BootstrapPlan::compute(&state, now);
    assert!(plan.runtime_needed);
    assert!(plan.ytdlp_needed);
    for component in Component::all() {
        state::mark_checked(&mut state, component, now);
    }
    let settled = BootstrapPlan::compute(&state, now);
    assert!(!settled.runtime_needed);
    assert!(!settled.ytdlp_needed);
}
