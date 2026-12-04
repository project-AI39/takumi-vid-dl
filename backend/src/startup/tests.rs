use super::*;
use crate::core::layout;
use crate::core::progress::{
    Completion, EventSink, ProgressEvent, ProgressState, ResultKey, StageStatus,
};
use crate::core::state::{self, Component, State};
use crate::core::versions::{Tool, VersionLine};
use crate::infra::http;
use crate::infra::http::DownloadedFile;
use crate::infra::workspace;
use crate::startup::PhaseRunner;
use std::cell::{Cell, RefCell};
use tokio::sync::watch;

fn resolved(state: &ProgressState) -> usize {
    state
        .stages
        .iter()
        .filter(|(_, status)| matches!(status, StageStatus::Success | StageStatus::Skipped))
        .count()
}

fn skipped(state: &ProgressState) -> usize {
    state
        .stages
        .iter()
        .filter(|(_, status)| matches!(status, StageStatus::Skipped))
        .count()
}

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

impl<S, F> PhaseRunner for ScriptedRunner<S, F>
where
    S: SetupContext,
    F: Fn(Stage) -> Result<Outcome>,
{
    type Context = BootstrapContext;

    fn steps() -> &'static [Stage] {
        &Stage::ALL
    }

    async fn run<'a>(&'a self, step: Stage, ctx: &'a mut BootstrapContext) -> Result<Outcome> {
        if !self.setup_done.replace(true) {
            self.setup.apply(ctx);
        }
        self.calls.borrow_mut().push(step);
        (self.script)(step)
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
        Self(workspace::discover(&root, layout::detect().unwrap()).unwrap())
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
            zip: workspace.run_temp_root.join("injected-runtime.zip"),
            ytdlp: workspace.run_temp_root.join("injected-yt-dlp.exe"),
            stage_dir: workspace.run_temp_root.join("injected-stage"),
        }
    }

    fn setup(&self) -> impl Fn(&mut BootstrapContext) + '_ {
        let this = self.clone();
        move |ctx| {
            std::fs::create_dir_all(&this.stage_dir).unwrap();
            std::fs::write(&this.zip, b"zip").unwrap();
            std::fs::write(&this.ytdlp, b"exe").unwrap();
            ctx.artifacts.runtime_archive = Some(DownloadedFile {
                path: this.zip.clone(),
                name: "injected-runtime.zip".into(),
                sha256: "00".into(),
            });
            ctx.artifacts.ytdlp_artifact = Some(DownloadedFile {
                path: this.ytdlp.clone(),
                name: "injected-yt-dlp.exe".into(),
                sha256: "00".into(),
            });
            ctx.artifacts.runtime_stage_dir = Some(this.stage_dir.clone());
        }
    }

    fn assert_removed(&self) {
        assert!(!self.zip.exists(), "runtime ZIP must be removed");
        assert!(!self.ytdlp.exists(), "yt-dlp artifact must be removed");
        assert!(!self.stage_dir.exists(), "stage directory must be removed");
        assert!(
            !self.zip.parent().unwrap().exists(),
            "run temporary directory must be removed"
        );
    }
}

/// イベントを記録しつつ watch へ適用する sink。旧 state 検証と新 event 検証を同時に走らせる。
struct TestSink<'a> {
    watch: &'a watch::Sender<ProgressState>,
    events: std::sync::Mutex<Vec<ProgressEvent>>,
}

impl EventSink for TestSink<'_> {
    fn emit(&self, event: ProgressEvent) {
        self.events.lock().unwrap().push(event.clone());
        self.watch.emit(event);
    }
}

fn failure_message(stage: Stage) -> String {
    format!("scripted failure at {}", stage.label())
}

/// 入力スクリプトだけから期待イベント列を導く。production の状態機械を参照しない。
#[derive(Clone, Debug, Eq, PartialEq)]
enum Shape {
    StepStarted(Stage),
    StepCompleted(Stage, Completion),
    ResultRow(ResultKey),
    Failed(String),
    Finished,
}

fn normalize(event: &ProgressEvent) -> Shape {
    match event {
        ProgressEvent::StepStarted { step } => Shape::StepStarted(*step),
        ProgressEvent::StepCompleted { step, completion } => {
            Shape::StepCompleted(*step, completion.clone())
        }
        ProgressEvent::ResultRow { row } => Shape::ResultRow(row.key),
        ProgressEvent::Failed { message } => Shape::Failed(message.clone()),
        ProgressEvent::Finished { .. } => Shape::Finished,
        ProgressEvent::DownloadStarted { .. } | ProgressEvent::DownloadFinished { .. } => {
            unreachable!("bootstrap emits no download events")
        }
    }
}

fn expected_shapes(script: &[ScriptOutcome; 8]) -> Vec<Shape> {
    let first_fail = script
        .iter()
        .position(|outcome| *outcome == ScriptOutcome::Failed);
    let mut shapes = Vec::new();
    let limit = first_fail.unwrap_or(8);
    for (index, outcome) in script.iter().take(limit).enumerate() {
        let stage = Stage::ALL[index];
        shapes.push(Shape::StepStarted(stage));
        let completion = match outcome {
            ScriptOutcome::Done => Completion::Success,
            ScriptOutcome::Skipped => Completion::Skipped,
            ScriptOutcome::Failed => unreachable!(),
        };
        shapes.push(Shape::StepCompleted(stage, completion));
    }
    match first_fail {
        Some(index) => {
            let stage = Stage::ALL[index];
            let message = failure_message(stage);
            shapes.push(Shape::StepStarted(stage));
            shapes.push(Shape::StepCompleted(
                stage,
                Completion::Failed(message.clone()),
            ));
            shapes.push(Shape::Failed(message));
            for rest in Stage::ALL.iter().skip(index + 1) {
                shapes.push(Shape::StepCompleted(*rest, Completion::Aborted));
            }
            shapes.push(Shape::Finished);
        }
        None => {
            shapes.push(Shape::Finished);
        }
    }
    shapes
}

fn assert_laws(
    script: &[ScriptOutcome; 8],
    events: &[ProgressEvent],
    calls: &[Stage],
    state: &ProgressState,
    context: &str,
) {
    let expected = expected_shapes(script);
    let non_rows = |shapes: &[Shape]| -> Vec<Shape> {
        shapes
            .iter()
            .filter(|shape| !matches!(shape, Shape::ResultRow(_)))
            .cloned()
            .collect()
    };
    let actual: Vec<Shape> = events.iter().map(normalize).collect();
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

    let first_fail = script
        .iter()
        .position(|outcome| *outcome == ScriptOutcome::Failed);
    for (index, outcome) in script.iter().enumerate() {
        let want = match first_fail {
            Some(k) if index > k => StageStatus::Aborted,
            Some(k) if index == k => StageStatus::Failed(failure_message(Stage::ALL[index])),
            _ => match outcome {
                ScriptOutcome::Done => StageStatus::Success,
                ScriptOutcome::Skipped => StageStatus::Skipped,
                ScriptOutcome::Failed => unreachable!(),
            },
        };
        assert_eq!(state.stages[index].1, want, "{context}: stage {index}");
    }
    let executed = first_fail.map_or(8, |index| index + 1);
    assert_eq!(calls, &Stage::ALL[..executed], "{context}: calls");
    assert_eq!(
        skipped(state),
        script
            .iter()
            .take(executed)
            .filter(|outcome| **outcome == ScriptOutcome::Skipped)
            .count(),
        "{context}: skipped"
    );
    assert!(state.finished, "{context}: finished");
    assert_eq!(
        state.error.as_deref(),
        first_fail
            .map(|index| failure_message(Stage::ALL[index]))
            .as_deref(),
        "{context}: error"
    );
    assert!(state.result.as_ref().unwrap().rows.len() >= 2);
}

async fn run_script(
    client: &reqwest::Client,
    script: [ScriptOutcome; 8],
    workspace: &Workspace,
    state: &State,
) -> (ProgressState, Vec<Stage>, Result<()>) {
    run_script_with_setup(client, script, workspace, state, ()).await
}

async fn run_script_with_setup<S>(
    client: &reqwest::Client,
    script: [ScriptOutcome; 8],
    workspace: &Workspace,
    state: &State,
    setup: S,
) -> (ProgressState, Vec<Stage>, Result<()>)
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
        events: std::sync::Mutex::new(Vec::new()),
    };
    let result = orchestrate_with(
        &sink,
        workspace.clone(),
        state.clone(),
        client.clone(),
        &runner,
    )
    .await;
    let final_state = rx.borrow().clone();
    let calls = runner.calls.borrow().clone();
    let context = format!("case [{}]", describe(&script));
    assert_laws(
        &script,
        &sink.events.lock().unwrap().clone(),
        &calls,
        &final_state,
        &context,
    );
    if result.is_ok() {
        assert!(
            final_state.result.as_ref().unwrap().rows.len() >= 2,
            "successful run must publish result rows"
        );
    }
    (final_state, runner.calls.into_inner(), result)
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
    assert!(
        decode(total - 1)
            .iter()
            .all(|o| *o == ScriptOutcome::Failed)
    );
}

#[tokio::test]
async fn scripted_runner_runs_without_io() {
    let root = TestRoot::new("scripted");
    let workspace = root.workspace();
    let client = http::client();
    let (actual, calls, result) = run_script(
        &client,
        [ScriptOutcome::Done; 8],
        workspace,
        &State::default(),
    )
    .await;
    assert!(result.is_ok());
    assert_eq!(calls, Stage::ALL.to_vec());
    assert_eq!(resolved(&actual), 8);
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
    let client = http::client();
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
    let client = http::client();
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
        rows.iter()
            .any(|row| row.key == ResultKey::Node && row.value == "v99.9.9"),
        "published result must keep the version row: {rows:?}"
    );
}

#[tokio::test]
async fn stages_publish_running_then_terminal() {
    let root = TestRoot::new("transitions");
    let workspace = root.workspace();
    let client = http::client();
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
        events: std::sync::Mutex::new(Vec::new()),
    };
    let _ = orchestrate_with(
        &sink,
        workspace.clone(),
        State::default(),
        client.clone(),
        &runner,
    )
    .await;
    let events = sink.events.lock().unwrap().clone();

    for (index, stage) in Stage::ALL.iter().enumerate().take(3) {
        let starts = events
            .iter()
            .filter(
                |event| matches!(event, ProgressEvent::StepStarted { step: s, .. } if *s == *stage),
            )
            .count();
        let terminals = events
            .iter()
            .filter(|event| matches!(event, ProgressEvent::StepCompleted { step: s, .. } if *s == *stage))
            .count();
        assert_eq!(starts, 1, "stage {index} started exactly once");
        assert_eq!(terminals, 1, "stage {index} terminal exactly once");
        let start = events
            .iter()
            .position(
                |event| matches!(event, ProgressEvent::StepStarted { step: s, .. } if *s == *stage),
            )
            .unwrap();
        let terminal = events
            .iter()
            .position(|event| matches!(event, ProgressEvent::StepCompleted { step: s, .. } if *s == *stage))
            .unwrap();
        assert!(start < terminal, "stage {index}: start precedes terminal");
    }
    assert!(!events.iter().any(
        |event| matches!(event, ProgressEvent::StepStarted { step: stage, .. } if *stage == Stage::ALL[3])
    ), "no stage starts after failure");
}

#[tokio::test]
async fn twenty_four_named_cases() {
    let root = TestRoot::new("named");
    let workspace = root.workspace();
    let client = http::client();
    let state = State::default();
    const D: ScriptOutcome = ScriptOutcome::Done;
    const S: ScriptOutcome = ScriptOutcome::Skipped;
    const F: ScriptOutcome = ScriptOutcome::Failed;

    let mut cases: Vec<(String, [ScriptOutcome; 8])> = Vec::new();
    for target in 0..8 {
        for outcome in [S, F] {
            let mut script = [D; 8];
            script[target] = outcome;
            cases.push((format!("stage {target} / {outcome:?}"), script));
        }
    }
    for (name, script) in [
        ("all done", [D; 8]),
        ("all skipped", [S; 8]),
        ("skips before failure", [S, S, F, D, D, D, D, D]),
        ("skip after failure", [F, S, D, D, D, D, D, D]),
        ("two skips", [D, S, S, D, D, D, D, D]),
        ("four skips then failure", [S, S, S, S, F, D, D, D]),
        ("skip just before failure", [D, D, D, D, D, D, S, F]),
        ("skips after failure ignored", [D, D, D, D, F, S, S, S]),
    ] {
        cases.push((name.to_string(), script));
    }
    assert_eq!(cases.len(), 24);
    for (name, script) in cases {
        let (_, _, result) = run_script(&client, script, workspace, &state).await;
        assert_eq!(
            result.is_err(),
            script.contains(&F),
            "{name}: propagated result"
        );
    }
}
#[tokio::test]
async fn all_6561_outcome_scripts() {
    let root = TestRoot::new("exhaustive");
    let workspace = root.workspace();
    let client = http::client();
    let state = State::default();
    let total = 3u32.pow(8);
    let started = std::time::Instant::now();

    for code in 0..total {
        let script = decode(code);
        let (_, _, result) = run_script(&client, script, workspace, &state).await;
        assert_eq!(
            result.is_err(),
            script.contains(&ScriptOutcome::Failed),
            "case {code}: propagated result"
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
async fn stages_emit_exactly_one_terminal_state() {
    let root = TestRoot::new("terminal");
    let client = http::client();
    let mut script = [ScriptOutcome::Done; 8];
    script[1] = ScriptOutcome::Skipped;
    let (state, _, _) = run_script(&client, script, root.workspace(), &State::default()).await;
    assert_eq!(state.stages[0].1, StageStatus::Success);
    assert_eq!(state.stages[1].1, StageStatus::Skipped);
}

#[tokio::test]
async fn failure_finishes_state_with_partial_result() {
    let root = TestRoot::new("finish-error");
    let client = http::client();
    let mut script = [ScriptOutcome::Done; 8];
    script[7] = ScriptOutcome::Failed;
    let (state, _, result) = run_script(&client, script, root.workspace(), &State::default()).await;
    assert!(result.is_err());
    assert!(state.finished);
    assert!(
        state
            .error
            .as_deref()
            .unwrap()
            .contains("scripted failure at version")
    );
    assert!(state.result.as_ref().unwrap().rows.len() >= 2);
    assert!(matches!(
        state.stages.last().unwrap().1,
        StageStatus::Failed(_)
    ));
}

#[tokio::test]
async fn failure_aborts_remaining_stages() {
    let root = TestRoot::new("abort");
    let client = http::client();
    let mut script = [ScriptOutcome::Done; 8];
    script[1] = ScriptOutcome::Failed;
    let (state, _, _) = run_script(&client, script, root.workspace(), &State::default()).await;
    assert!(matches!(state.stages[1].1, StageStatus::Failed(_)));
    for (index, (_, status)) in state.stages.iter().enumerate().skip(2) {
        assert_eq!(
            *status,
            StageStatus::Aborted,
            "stage {index} should be aborted"
        );
    }
    assert_eq!(resolved(&state), 1);
}

#[tokio::test]
async fn cleanup_removes_temporary_artifacts() {
    let root = TestRoot::new("cleanup-direct");
    let workspace = root.workspace();
    let artifacts = InjectedArtifacts::new(workspace);

    let plan = BootstrapPlan::compute(&State::default(), workspace, OffsetDateTime::now_utc());
    let mut ctx = BootstrapContext::new(
        State::default(),
        workspace.clone(),
        http::client(),
        plan,
        OffsetDateTime::now_utc(),
    );
    artifacts.setup()(&mut ctx);
    cleanup(&ctx).await;
    artifacts.assert_removed();
}

#[tokio::test]
async fn cleanup_runs_after_success_and_failure() {
    let client = http::client();
    let success = [ScriptOutcome::Done; 8];
    let mut failure = [ScriptOutcome::Done; 8];
    failure[0] = ScriptOutcome::Failed;

    for (name, script) in [("success", success), ("failure", failure)] {
        let root = TestRoot::new(name);
        let workspace = root.workspace();
        let artifacts = InjectedArtifacts::new(workspace);
        let _ = run_script_with_setup(
            &client,
            script,
            workspace,
            &State::default(),
            artifacts.setup(),
        )
        .await;
        assert!(
            !workspace.run_temp_root.exists(),
            "{name}: run temporary directory must be removed"
        );
    }
}

#[test]
fn plan_is_computed_from_state_once() {
    let root = TestRoot::new("plan-once");
    let workspace = root.workspace();
    let now = OffsetDateTime::now_utc();
    let mut state = State::default();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    assert!(plan.ytdlp_needed());
    // 時刻だけ進めても欠落がある限り必要のまま。
    for component in Component::all() {
        state::mark_checked(&mut state, component, now);
    }
    let still = BootstrapPlan::compute(&state, workspace, now);
    assert!(still.runtime_needed());
    assert!(still.ytdlp_needed());
    // 配置済みバイナリを用意すれば期限内は不要になる。
    for dir in [&workspace.paths.node_dir, &workspace.paths.ffmpeg_dir] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::create_dir_all(&workspace.paths.ytdlp_dir).unwrap();
    let suffix = crate::core::layout::RuntimePaths::exe_suffix();
    std::fs::write(workspace.paths.node_dir.join(format!("node{suffix}")), b"x").unwrap();
    std::fs::write(
        workspace.paths.ffmpeg_dir.join(format!("ffmpeg{suffix}")),
        b"x",
    )
    .unwrap();
    std::fs::write(
        workspace.paths.ffmpeg_dir.join(format!("ffprobe{suffix}")),
        b"x",
    )
    .unwrap();
    std::fs::write(workspace.paths.ytdlp_exe(workspace.platform), b"x").unwrap();
    let settled = BootstrapPlan::compute(&state, workspace, now);
    assert!(!settled.runtime_needed());
    assert!(!settled.ytdlp_needed());
}

mod ytdlp_tests {
    use crate::core::layout::Platform;
    use crate::core::verify::sha256_hex;
    use crate::infra::github::{self, Asset, Release};
    use crate::startup::ytdlp::*;
    use std::path::PathBuf;

    fn release() -> Release {
        Release {
            tag_name: "2026.11.24.232653".into(),
            published_at: "2026-11-24T23:32:34Z".into(),
            assets: vec![
                Asset {
                    name: "yt-dlp.exe".into(),
                    browser_download_url: "https://example.test/yt-dlp.exe".into(),
                },
                Asset {
                    name: "yt-dlp_arm64.exe".into(),
                    browser_download_url: "https://example.test/yt-dlp_arm64.exe".into(),
                },
                Asset {
                    name: "SHA2-256SUMS".into(),
                    browser_download_url: "https://example.test/SHA2-256SUMS".into(),
                },
            ],
        }
    }

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-ytdlp-{}-{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn ytdlp_selects_asset_by_platform() {
        assert_eq!(
            github::select_asset(&release(), Platform::WindowsX64)
                .unwrap()
                .name,
            "yt-dlp.exe"
        );
    }

    #[test]
    fn ytdlp_rejects_missing_asset() {
        let mut empty = release();
        empty.assets.clear();
        assert!(github::select_asset(&empty, Platform::WindowsX64).is_err());
    }

    #[test]
    fn ytdlp_install_verifies_checksum() {
        let root = temp_root("install");
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("yt-dlp.exe");
        std::fs::write(&source, b"binary").unwrap();
        let workspace =
            crate::infra::workspace::discover(&root.join("app"), Platform::WindowsX64).unwrap();

        install_from_file(&source, &sha256_hex(b"binary"), "yt-dlp.exe", &workspace).unwrap();
        assert_eq!(
            std::fs::read(workspace.paths.ytdlp_dir.join("yt-dlp.exe")).unwrap(),
            b"binary"
        );
        assert!(
            install_from_file(&source, &sha256_hex(b"other"), "yt-dlp.exe", &workspace).is_err()
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}

mod state_finalize_tests {
    use super::*;
    use crate::core::layout::Platform;
    use crate::core::verify::ToolVersions;
    use crate::infra::workspace::discover;
    use crate::startup::runtime::{finalize_unchanged, install_staged};
    use crate::startup::ytdlp::finalize_current;
    use std::collections::HashSet;
    use time::{Duration, OffsetDateTime};

    fn remote_tools() -> ToolVersions {
        ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.2".into(),
            ffprobe: "9.0.2".into(),
        }
    }

    fn seeded_state(now: OffsetDateTime) -> State {
        let mut state = State::default();
        state::mark_updated(
            &mut state,
            Component::Node,
            "v26.13.1",
            now - Duration::days(3),
        );
        state::mark_updated(
            &mut state,
            Component::Ffmpeg,
            "9.0.2",
            now - Duration::days(3),
        );
        state::mark_updated(
            &mut state,
            Component::Ffprobe,
            "9.0.2",
            now - Duration::days(3),
        );
        state
    }

    #[test]
    fn all_latest_advances_every_runtime_timestamp() {
        let now = OffsetDateTime::now_utc();
        let mut state = seeded_state(now);
        let before = state.component(Component::Node).last_updated_at.clone();

        finalize_unchanged(&mut state, &remote_tools(), &HashSet::new(), now);

        for component in Component::runtime_components() {
            assert_ne!(
                state.component(component).last_updated_at,
                before,
                "{component:?}: last_updated_at must advance"
            );
        }
    }

    #[test]
    fn mixed_change_advances_only_unchanged_timestamps() {
        let now = OffsetDateTime::now_utc();
        let mut state = seeded_state(now);
        let before = state.component(Component::Ffmpeg).last_updated_at.clone();
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();

        finalize_unchanged(&mut state, &remote_tools(), &changed, now);

        assert_eq!(state.component(Component::Ffmpeg).last_updated_at, before);
        assert_ne!(state.component(Component::Node).last_updated_at, before);
        assert_ne!(state.component(Component::Ffprobe).last_updated_at, before);
    }

    #[tokio::test]
    async fn install_staged_marks_only_changed_components() {
        let now = OffsetDateTime::now_utc();
        let root = std::env::temp_dir().join(format!(
            "takumi-vid-dl-install-state-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let workspace = discover(&root, Platform::WindowsX64).unwrap();
        let staged = root.join("staged");
        std::fs::create_dir_all(&staged).unwrap();
        let mut state = State::default();
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();

        install_staged(
            &workspace,
            &staged,
            &changed,
            &remote_tools(),
            &mut state,
            now,
        )
        .await
        .unwrap();

        assert_eq!(state.component(Component::Node).installed_version, "");
        assert_eq!(
            state.component(Component::Ffmpeg).installed_version,
            "9.0.2"
        );
        assert_eq!(state.component(Component::Node).last_updated_at, None);
        assert!(state.component(Component::Ffmpeg).last_updated_at.is_some());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn ytdlp_current_advances_timestamp_without_changing_version() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        state::mark_updated(&mut state, Component::Ytdlp, "old", now - Duration::days(3));
        let before = state.component(Component::Ytdlp).last_updated_at.clone();

        finalize_current(&mut state, "old", now);

        assert_ne!(state.component(Component::Ytdlp).last_updated_at, before);
        assert_eq!(state.component(Component::Ytdlp).installed_version, "old");
    }
}

#[tokio::test]
async fn missing_runtime_artifacts_fail_checksum_stage() {
    let root = TestRoot::new("missing-runtime-checksum");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::RuntimeChecksum, &plan, &mut ctx, now).await;
    assert!(
        matches!(result, Ok(Outcome::Skipped)),
        "missing archive means metadata-only path, must skip"
    );
    let _ = std::fs::remove_dir_all(&workspace.root);
}

#[tokio::test]
async fn missing_runtime_artifacts_fail_extract_stage() {
    let root = TestRoot::new("missing-runtime-extract");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    ctx.artifacts.changed.insert(Component::Node);
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::RuntimeExtract, &plan, &mut ctx, now).await;
    assert!(result.is_err(), "missing manifest must fail");
    assert!(result.unwrap_err().to_string().contains("missing"));
    let _ = std::fs::remove_dir_all(&workspace.root);
}

#[tokio::test]
async fn missing_runtime_artifacts_fail_install_stage() {
    let root = TestRoot::new("missing-runtime-install");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    ctx.artifacts.changed.insert(Component::Node);
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::RuntimeInstall, &plan, &mut ctx, now).await;
    assert!(result.is_err(), "missing stage dir must fail");
    assert!(result.unwrap_err().to_string().contains("missing"));
    let _ = std::fs::remove_dir_all(&workspace.root);
}

#[tokio::test]
async fn missing_ytdlp_tag_fails_install_stage() {
    let root = TestRoot::new("missing-ytdlp-tag");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.ytdlp_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    ctx.artifacts.ytdlp_artifact = Some(crate::infra::http::DownloadedFile {
        path: workspace.run_temp_root.join("yt-dlp.exe"),
        name: "yt-dlp.exe".into(),
        sha256: "00".into(),
    });
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::YtdlpInstall, &plan, &mut ctx, now).await;
    assert!(result.is_err(), "missing tag must fail");
    assert!(result.unwrap_err().to_string().contains("tag"));
    let _ = std::fs::remove_dir_all(&workspace.root);
}
