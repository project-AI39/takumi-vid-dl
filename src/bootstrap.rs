use std::future::Future;
use std::time::Instant;

use anyhow::{anyhow, Context, Result};
use time::OffsetDateTime;
use tokio::sync::watch;

use crate::http;
use crate::platform;
use crate::preflight::{self, Preflight};
use crate::progress::{
    BootstrapContext, BootstrapPlan, Outcome, ProgressState, ResultData, Stage, StageStatus,
};
use crate::state::{self, Component, State};
use crate::ui;
use crate::{runtime, versions, ytdlp};

pub async fn run() -> Result<Vec<String>> {
    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow!("executable has no parent directory"))?;
    let detected = platform::detect()?;
    let preflight = preflight::check(root, detected)?;
    let state = state::load(&preflight.state_path)?;

    let (tx, rx) = watch::channel(ProgressState::default());
    let worker_tx = tx.clone();
    drop(tx);

    let ui_task = tokio::spawn(ui::run(rx));
    let worker = tokio::spawn(orchestrate(worker_tx, preflight, state));

    let lines = worker.await.context("bootstrap task failed")?;
    ui_task.await.context("ui task failed")??;
    lines
}

async fn orchestrate(
    tx: watch::Sender<ProgressState>,
    preflight: Preflight,
    state: State,
) -> Result<Vec<String>> {
    orchestrate_with(tx, preflight, state, http::client(), &RealRunner).await
}

/// 各段階の実行手段。本番は `Stage::execute`、テストは結果だけを返す実装を渡す。
trait StageRunner {
    fn run<'a>(
        &'a self,
        stage: Stage,
        plan: &'a BootstrapPlan,
        ctx: &'a mut BootstrapContext,
        now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a;
}

struct RealRunner;

impl StageRunner for RealRunner {
    fn run<'a>(
        &'a self,
        stage: Stage,
        plan: &'a BootstrapPlan,
        ctx: &'a mut BootstrapContext,
        now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        Stage::execute(stage, plan, ctx, now)
    }
}

async fn orchestrate_with<R: StageRunner>(
    tx: watch::Sender<ProgressState>,
    preflight: Preflight,
    state: State,
    client: reqwest::Client,
    runner: &R,
) -> Result<Vec<String>> {
    let started = Instant::now();
    let now = OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, now);
    let mut ctx = BootstrapContext::new(state, preflight, client);

    let outcome = async {
        for stage in Stage::ALL {
            let partial = ResultData {
                lines: result_lines(&ctx),
                elapsed: started.elapsed(),
            };
            let operation = runner.run(stage, &plan, &mut ctx, now);
            run_stage(&tx, stage, operation, partial).await?;
        }
        Ok(result_lines(&ctx))
    }
    .await;

    // 成功・失敗のどちらでも一時成果物を片付ける。
    cleanup(&ctx).await;

    match &outcome {
        Ok(lines) => {
            let result = ResultData {
                lines: lines.clone(),
                elapsed: started.elapsed(),
            };
            tx.send_modify(|state| state.finish_success(result));
        }
        Err(_) => {} // run_stage が失敗状態と部分 Result を公開済み
    }
    outcome
}

async fn run_stage<F>(
    tx: &watch::Sender<ProgressState>,
    stage: Stage,
    operation: F,
    partial: ResultData,
) -> Result<Outcome>
where
    F: Future<Output = Result<Outcome>>,
{
    tx.send_modify(|state| state.set(stage, StageStatus::Running));
    let outcome = operation.await;
    match &outcome {
        Ok(Outcome::Done) => tx.send_modify(|state| state.set(stage, StageStatus::Success)),
        Ok(Outcome::Skipped) => tx.send_modify(|state| state.set(stage, StageStatus::Skipped)),
        Err(error) => {
            let message = error.to_string();
            tx.send_modify(|state| {
                state.set(stage, StageStatus::Failed(message.clone()));
                state.abort_pending();
                state.finish_error(message, partial);
            });
        }
    }
    outcome
}

impl Stage {
    pub async fn execute(
        stage: Stage,
        plan: &BootstrapPlan,
        ctx: &mut BootstrapContext,
        now: OffsetDateTime,
    ) -> Result<Outcome> {
        match stage {
            Stage::OsDetection => Ok(Outcome::Done),
            Stage::RuntimeDownload => {
                if !plan.runtime_needed {
                    return Ok(Outcome::Skipped);
                }
                for component in Component::runtime_components() {
                    state::mark_checked(&mut ctx.state, component, now);
                }
                state::save(&ctx.preflight.state_path, &ctx.state)?;
                let (manifest, sums, artifact) =
                    runtime::fetch_runtime(&ctx.preflight, &ctx.client).await?;
                ctx.runtime_manifest = Some(manifest);
                ctx.runtime_sums = Some(sums);
                ctx.runtime_archive = Some(artifact);
                Ok(Outcome::Done)
            }
            Stage::RuntimeChecksum => {
                let (Some(manifest), Some(sums), Some(artifact)) = (
                    ctx.runtime_manifest.as_ref(),
                    ctx.runtime_sums.as_ref(),
                    ctx.runtime_archive.as_ref(),
                ) else {
                    return Ok(Outcome::Skipped);
                };
                let tools =
                    runtime::verify_runtime(manifest, sums, artifact, ctx.preflight.platform)?;
                ctx.changed
                    .extend(runtime::compare_components(&ctx.local_tools(), &tools));
                ctx.remote_tools = Some(tools);
                Ok(Outcome::Done)
            }
            Stage::RuntimeExtract => {
                if ctx.changed.is_empty() {
                    return Ok(Outcome::Skipped);
                }
                let (Some(manifest), Some(artifact)) =
                    (ctx.runtime_manifest.as_ref(), ctx.runtime_archive.as_ref())
                else {
                    return Ok(Outcome::Skipped);
                };
                let dir = runtime::extract_staged(&ctx.preflight, artifact, manifest, &ctx.changed)
                    .await?;
                ctx.runtime_stage_dir = Some(dir);
                Ok(Outcome::Done)
            }
            Stage::RuntimeInstall => {
                if ctx.changed.is_empty() {
                    return Ok(Outcome::Skipped);
                }
                let (Some(dir), Some(tools)) =
                    (ctx.runtime_stage_dir.as_deref(), ctx.remote_tools.as_ref())
                else {
                    return Ok(Outcome::Skipped);
                };
                let tools = tools.clone();
                runtime::install_staged(
                    &ctx.preflight,
                    dir,
                    &ctx.changed,
                    &tools,
                    &mut ctx.state,
                    now,
                )
                .await?;
                Ok(Outcome::Done)
            }
            Stage::YtdlpDownload => {
                if !plan.ytdlp_needed {
                    return Ok(Outcome::Skipped);
                }
                state::mark_checked(&mut ctx.state, Component::Ytdlp, now);
                state::save(&ctx.preflight.state_path, &ctx.state)?;
                let installed = ctx
                    .state
                    .component(Component::Ytdlp)
                    .installed_version
                    .clone();
                let (tag, artifact) =
                    ytdlp::fetch_ytdlp(&ctx.preflight, &ctx.client, &installed).await?;
                ctx.ytdlp_current = artifact.is_none();
                ctx.ytdlp_artifact = artifact;
                ctx.ytdlp_tag = Some(tag);
                Ok(Outcome::Done)
            }
            Stage::YtdlpInstall => {
                let Some(artifact) = ctx.ytdlp_artifact.clone() else {
                    return Ok(Outcome::Skipped);
                };
                let tag = ctx
                    .ytdlp_tag
                    .clone()
                    .ok_or_else(|| anyhow!("yt-dlp release tag is missing"))?;
                ytdlp::install_ytdlp(&ctx.preflight, &artifact, &mut ctx.state, &tag, now).await?;
                Ok(Outcome::Done)
            }
            Stage::VersionCheck => {
                let found =
                    versions::check_all(&ctx.preflight.runtime_root, ctx.preflight.platform)
                        .await?;
                ctx.versions = Some(found);
                Ok(Outcome::Done)
            }
        }
    }
}

fn result_lines(ctx: &BootstrapContext) -> Vec<String> {
    let mut lines = vec![
        format!("platform: {}", ctx.preflight.platform.id()),
        format!(
            "runtime directory: {}",
            ctx.preflight.runtime_root.display()
        ),
    ];
    if let Some(versions) = &ctx.versions {
        for version in versions {
            lines.push(format!("{}: {}", version.tool.name(), version.text));
        }
    }
    lines
}

async fn cleanup(ctx: &BootstrapContext) {
    if let Some(dir) = &ctx.runtime_stage_dir {
        runtime::remove_dir(dir).await;
    }
    if let Some(artifact) = &ctx.runtime_archive {
        runtime::remove_file(&artifact.path).await;
    }
    if let Some(artifact) = &ctx.ytdlp_artifact {
        runtime::remove_file(&artifact.path).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::TempArtifact;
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

    /// テスト用の preflight を保持し、panic を含む終了時に必ずルートを削除する。
    struct TestRoot(Preflight);

    impl TestRoot {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!(
                "bootstrap-outcome-matrix-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&root);
            Self(preflight::check(&root, platform::detect().unwrap()).unwrap())
        }

        fn preflight(&self) -> &Preflight {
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
                Some(k) if index == k => StageStatus::Failed(format!(
                    "scripted failure at {}",
                    Stage::ALL[index].label()
                )),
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
                "fail" => StageStatus::Failed(format!(
                    "scripted failure at {}",
                    Stage::ALL[index].label()
                )),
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

    /// 各段階の操作開始時点の状態を同期して記録する runner。
    /// `watch` は更新を畳み込むため、購読タスクではなく操作側で snapshot を取る。
    struct ObservingRunner<'a, F> {
        script: F,
        rx: &'a watch::Receiver<ProgressState>,
        snapshots: &'a RefCell<Vec<ProgressState>>,
    }

    impl<F> StageRunner for ObservingRunner<'_, F>
    where
        F: Fn(Stage) -> Result<Outcome>,
    {
        fn run<'a>(
            &'a self,
            stage: Stage,
            _plan: &'a BootstrapPlan,
            _ctx: &'a mut BootstrapContext,
            _now: OffsetDateTime,
        ) -> impl Future<Output = Result<Outcome>> + 'a {
            async move {
                self.snapshots.borrow_mut().push(self.rx.borrow().clone());
                (self.script)(stage)
            }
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
        fn new(preflight: &Preflight) -> Self {
            Self {
                zip: preflight.temp_root.join("injected-runtime.zip"),
                ytdlp: preflight.temp_root.join("injected-yt-dlp.exe"),
                stage_dir: preflight.temp_root.join("injected-stage"),
            }
        }

        fn setup(&self) -> impl Fn(&mut BootstrapContext) + '_ {
            let this = self.clone();
            move |ctx| {
                std::fs::create_dir_all(&this.stage_dir).unwrap();
                std::fs::write(&this.zip, b"zip").unwrap();
                std::fs::write(&this.ytdlp, b"exe").unwrap();
                ctx.runtime_archive = Some(TempArtifact {
                    path: this.zip.clone(),
                    name: "injected-runtime.zip".into(),
                    sha256: "00".into(),
                });
                ctx.ytdlp_artifact = Some(TempArtifact {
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

    async fn run_script(
        client: &reqwest::Client,
        script: [ScriptOutcome; 8],
        preflight: &Preflight,
        state: &State,
    ) -> (ProgressState, Vec<Stage>, Result<Vec<String>>) {
        run_script_with_setup(client, script, preflight, state, ()).await
    }

    async fn run_script_with_setup<S>(
        client: &reqwest::Client,
        script: [ScriptOutcome; 8],
        preflight: &Preflight,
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
        let result = orchestrate_with(
            tx,
            preflight.clone(),
            state.clone(),
            client.clone(),
            &runner,
        )
        .await;
        let final_state = rx.borrow().clone();
        if let Ok(lines) = &result {
            let published = &final_state
                .result
                .as_ref()
                .expect("successful run must publish a result")
                .lines;
            assert_eq!(
                published, lines,
                "returned lines must match published result"
            );
        }
        (final_state, runner.calls.into_inner(), result)
    }

    async fn collect_transitions(
        client: &reqwest::Client,
        script: [ScriptOutcome; 8],
        preflight: &Preflight,
        state: &State,
    ) -> Vec<ProgressState> {
        let (tx, rx) = watch::channel(ProgressState::default());
        let snapshots = RefCell::new(Vec::new());
        let runner = ObservingRunner {
            script: move |stage| {
                let index = Stage::ALL
                    .iter()
                    .position(|candidate| *candidate == stage)
                    .expect("stage must be registered");
                script[index].result(stage)
            },
            rx: &rx,
            snapshots: &snapshots,
        };
        let _ = orchestrate_with(
            tx,
            preflight.clone(),
            state.clone(),
            client.clone(),
            &runner,
        )
        .await;
        snapshots.borrow_mut().push(rx.borrow().clone());
        snapshots.into_inner()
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
        assert!(result.lines.len() >= 2, "{context}: result lines");
        assert!(
            result.lines[0].starts_with("platform: "),
            "{context}: platform line"
        );
        assert!(
            result.lines[1].starts_with("runtime directory: "),
            "{context}: runtime directory line"
        );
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
        let preflight = root.preflight();
        let client = http::client();
        let (actual, calls, result) = run_script(
            &client,
            [ScriptOutcome::Done; 8],
            &preflight,
            &State::default(),
        )
        .await;
        assert!(result.is_ok());
        assert_eq!(calls, Stage::ALL.to_vec());
        assert_eq!(actual.resolved(), 8);
        assert_eq!(
            std::fs::read_dir(&preflight.temp_root).unwrap().count(),
            0,
            "temporary directory must stay empty"
        );
    }

    #[tokio::test]
    async fn cleanup_runs_on_success_and_failure() {
        let root = TestRoot::new("cleanup-orchestrator");
        let preflight = root.preflight();
        let client = http::client();
        let artifacts = InjectedArtifacts::new(preflight);

        let (actual, _, result) = run_script_with_setup(
            &client,
            [ScriptOutcome::Done; 8],
            preflight,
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
            preflight,
            &State::default(),
            artifacts.setup(),
        )
        .await;
        artifacts.assert_removed();
        assert!(result.is_err());
        assert!(actual.finished);
        assert!(actual.error.is_some());
        assert_eq!(
            std::fs::read_dir(&preflight.temp_root).unwrap().count(),
            0,
            "temporary directory must stay empty"
        );
    }

    #[tokio::test]
    async fn version_line_is_kept_on_failure() {
        let root = TestRoot::new("version-line");
        let preflight = root.preflight();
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
            run_script_with_setup(&client, script, preflight, &State::default(), setup).await;

        assert!(result.is_err());
        let lines = &actual.result.as_ref().unwrap().lines;
        assert!(
            lines.iter().any(|line| line == "Node.js: v99.9.9"),
            "published result must keep the version line: {lines:?}"
        );
    }

    #[tokio::test]
    async fn stages_publish_running_then_terminal() {
        let root = TestRoot::new("transitions");
        let preflight = root.preflight();
        let client = http::client();
        let mut script = [ScriptOutcome::Done; 8];
        script[2] = ScriptOutcome::Failed;

        let snapshots = collect_transitions(&client, script, preflight, &State::default()).await;
        assert_eq!(
            snapshots.len(),
            4,
            "3 operation starts plus the final state"
        );

        for (index, snapshot) in snapshots.iter().enumerate().take(3) {
            assert_eq!(
                snapshot.stages[index].1,
                StageStatus::Running,
                "stage {index} must be running at operation start"
            );
            assert!(
                snapshot.stages[..index].iter().all(|(_, status)| matches!(
                    status,
                    StageStatus::Success | StageStatus::Skipped
                )),
                "earlier stages must be terminal at stage {index}"
            );
        }

        let final_state = snapshots.last().unwrap();
        assert!(final_state.stages[..2]
            .iter()
            .all(|(_, status)| *status == StageStatus::Success));
        assert!(matches!(final_state.stages[2].1, StageStatus::Failed(_)));
        assert!(final_state.stages[3..]
            .iter()
            .all(|(_, status)| *status == StageStatus::Aborted));
        assert!(final_state.finished);

        for pair in snapshots.windows(2) {
            for (index, (before, after)) in pair[0].stages.iter().zip(&pair[1].stages).enumerate() {
                assert!(
                    !matches!(
                        before.1,
                        StageStatus::Success
                            | StageStatus::Skipped
                            | StageStatus::Failed(_)
                            | StageStatus::Aborted
                    ) || after.1 != StageStatus::Running,
                    "stage {index} regressed to running after terminal"
                );
            }
        }
    }

    #[tokio::test]
    async fn twenty_four_named_cases() {
        let root = TestRoot::new("named");
        let preflight = root.preflight();
        let client = http::client();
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

            let (actual, calls, result) = run_script(&client, script, &preflight, &state).await;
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

            let (actual, calls, result) = run_script(&client, script, &preflight, &state).await;
            assert_state(&actual, &calls, &expected, &context);
            assert_eq!(result.is_err(), has_error, "{context}: propagated result");
        }
    }

    #[tokio::test]
    async fn all_6561_outcome_scripts() {
        let root = TestRoot::new("exhaustive");
        let preflight = root.preflight();
        let client = http::client();
        let state = State::default();
        let total = 3u32.pow(8);
        let started = std::time::Instant::now();

        for code in 0..total {
            let script = decode(code);
            let expected = expected_from_script(&script);
            let (actual, calls, result) = run_script(&client, script, &preflight, &state).await;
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
            std::fs::read_dir(&preflight.temp_root).unwrap().count(),
            0,
            "temporary directory must stay empty"
        );
        assert_eq!(total, 6561);
        let root_path = preflight.root.clone();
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
            lines: vec!["platform: windows-x64".into()],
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
        assert_eq!(state.result.as_ref().unwrap().lines, partial.lines);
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
        let preflight = root.preflight();
        let artifacts = InjectedArtifacts::new(preflight);

        let mut ctx = BootstrapContext::new(State::default(), preflight.clone(), http::client());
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
}
