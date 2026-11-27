use std::collections::HashSet;
use std::future::Future;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{anyhow, Context, Result};
use time::OffsetDateTime;
use tokio::sync::watch;

use crate::integrity::{AggregateManifest, ToolVersions};
use crate::net::{self, DownloadedFile};
use crate::platform;
use crate::progress::{
    Completion, EventSink, Outcome, Phase, ProgressEvent, ProgressState, ResultData, ResultKey,
    ResultRow, Stage,
};
use crate::state::{self, Component, State};
use crate::ui;
use crate::versions::VersionLine;
use crate::workspace::{self, Workspace};
use crate::{runtime, versions, ytdlp};

#[derive(Clone, Debug)]
pub struct BootstrapPlan {
    pub runtime_needed: bool,
    pub ytdlp_needed: bool,
}

impl BootstrapPlan {
    pub fn compute(state: &crate::state::State, now: OffsetDateTime) -> Self {
        let runtime_needed = Component::runtime_components()
            .iter()
            .any(|component| crate::state::needs_check(state, *component, now));
        let ytdlp_needed = crate::state::needs_check(state, Component::Ytdlp, now);
        Self {
            runtime_needed,
            ytdlp_needed,
        }
    }
}

#[derive(Debug)]
pub struct BootstrapContext {
    pub state: crate::state::State,
    pub workspace: Workspace,
    pub client: reqwest::Client,
    pub runtime_archive: Option<DownloadedFile>,
    pub runtime_manifest: Option<AggregateManifest>,
    pub runtime_sums: Option<std::collections::HashMap<String, String>>,
    pub remote_tools: Option<ToolVersions>,
    pub runtime_stage_dir: Option<PathBuf>,
    pub changed: HashSet<Component>,
    pub ytdlp_current: bool,
    pub ytdlp_tag: Option<String>,
    pub ytdlp_artifact: Option<DownloadedFile>,
    pub versions: Option<Vec<VersionLine>>,
}

impl BootstrapContext {
    pub fn new(state: crate::state::State, workspace: Workspace, client: reqwest::Client) -> Self {
        Self {
            state,
            workspace,
            client,
            runtime_archive: None,
            runtime_manifest: None,
            runtime_sums: None,
            remote_tools: None,
            runtime_stage_dir: None,
            changed: HashSet::new(),
            ytdlp_current: false,
            ytdlp_tag: None,
            ytdlp_artifact: None,
            versions: None,
        }
    }

    pub fn local_tools(&self) -> ToolVersions {
        let state = &self.state;
        ToolVersions {
            node: state.component(Component::Node).installed_version.clone(),
            ffmpeg: state.component(Component::Ffmpeg).installed_version.clone(),
            ffprobe: state
                .component(Component::Ffprobe)
                .installed_version
                .clone(),
        }
    }
}

pub async fn run() -> Result<Vec<String>> {
    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow!("executable has no parent directory"))?;
    let detected = platform::detect()?;
    let workspace = workspace::discover(root, detected)?;
    let state = state::load(&workspace.state_path)?;

    let (tx, rx) = watch::channel(ProgressState::default());
    let worker_tx = tx.clone();
    drop(tx);

    let ui_task = tokio::spawn(ui::run(rx));
    let worker = tokio::spawn(orchestrate(worker_tx, workspace, state));

    let lines = worker.await.context("bootstrap task failed")?;
    ui_task.await.context("ui task failed")??;
    lines
}

async fn orchestrate(
    tx: watch::Sender<ProgressState>,
    workspace: Workspace,
    state: State,
) -> Result<Vec<String>> {
    orchestrate_with(&tx, workspace, state, net::client(), &RealRunner).await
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

async fn orchestrate_with<S: EventSink, R: StageRunner>(
    sink: &S,
    workspace: Workspace,
    state: State,
    client: reqwest::Client,
    runner: &R,
) -> Result<Vec<String>> {
    let started = Instant::now();
    let now = OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, now);
    let mut ctx = BootstrapContext::new(state, workspace, client);

    sink.emit(ProgressEvent::PhaseStarted {
        phase: Phase::Bootstrap,
    });
    let outcome = async {
        for stage in Stage::ALL {
            let partial = ResultData {
                rows: result_rows(&ctx),
                elapsed: started.elapsed(),
            };
            let operation = runner.run(stage, &plan, &mut ctx, now);
            run_stage(sink, stage, operation, partial).await?;
        }
        Ok(result_rows(&ctx))
    }
    .await;

    // 成功・失敗のどちらでも一時成果物を片付ける。
    cleanup(&ctx).await;

    match &outcome {
        Ok(rows) => {
            for row in rows.clone() {
                sink.emit(ProgressEvent::ResultRow { row });
            }
            sink.emit(ProgressEvent::PhaseCompleted {
                phase: Phase::Bootstrap,
                elapsed: started.elapsed(),
            });
            sink.emit(ProgressEvent::Finished {
                elapsed: started.elapsed(),
            });
        }
        Err(_) => {} // run_stage が失敗状態と部分 Result を公開済み
    }
    outcome.map(|rows| rows.iter().map(ResultRow::cli_line).collect())
}

async fn run_stage<S: EventSink, F>(
    sink: &S,
    stage: Stage,
    operation: F,
    partial: ResultData,
) -> Result<Outcome>
where
    F: Future<Output = Result<Outcome>>,
{
    sink.emit(ProgressEvent::StepStarted {
        phase: Phase::Bootstrap,
        stage,
    });
    let outcome = operation.await;
    match &outcome {
        Ok(Outcome::Done) => sink.emit(ProgressEvent::StepCompleted {
            phase: Phase::Bootstrap,
            stage,
            completion: Completion::Success,
        }),
        Ok(Outcome::Skipped) => sink.emit(ProgressEvent::StepCompleted {
            phase: Phase::Bootstrap,
            stage,
            completion: Completion::Skipped,
        }),
        Err(error) => {
            let message = error.to_string();
            sink.emit(ProgressEvent::StepCompleted {
                phase: Phase::Bootstrap,
                stage,
                completion: Completion::Failed(message.clone()),
            });
            for row in partial.rows {
                sink.emit(ProgressEvent::ResultRow { row });
            }
            sink.emit(ProgressEvent::Failed {
                phase: Phase::Bootstrap,
                message,
            });
            let index = Stage::ALL
                .iter()
                .position(|candidate| *candidate == stage)
                .expect("stage must be registered");
            for rest in Stage::ALL.iter().skip(index + 1) {
                sink.emit(ProgressEvent::StepCompleted {
                    phase: Phase::Bootstrap,
                    stage: *rest,
                    completion: Completion::Aborted,
                });
            }
            sink.emit(ProgressEvent::Finished {
                elapsed: partial.elapsed,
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
                state::save(&ctx.workspace.state_path, &ctx.state)?;
                let (manifest, sums, artifact) =
                    runtime::fetch_runtime(&ctx.workspace, &ctx.client).await?;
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
                    runtime::verify_runtime(manifest, sums, artifact, ctx.workspace.platform)?;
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
                let dir = runtime::extract_staged(&ctx.workspace, artifact, manifest, &ctx.changed)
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
                    &ctx.workspace,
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
                state::save(&ctx.workspace.state_path, &ctx.state)?;
                let installed = ctx
                    .state
                    .component(Component::Ytdlp)
                    .installed_version
                    .clone();
                let (tag, artifact) =
                    ytdlp::fetch_ytdlp(&ctx.workspace, &ctx.client, &installed).await?;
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
                ytdlp::install_ytdlp(&ctx.workspace, &artifact, &mut ctx.state, &tag, now).await?;
                Ok(Outcome::Done)
            }
            Stage::VersionCheck => {
                let found =
                    versions::check_all(&ctx.workspace.paths, ctx.workspace.platform).await?;
                ctx.versions = Some(found);
                Ok(Outcome::Done)
            }
        }
    }
}

fn result_rows(ctx: &BootstrapContext) -> Vec<ResultRow> {
    let mut rows = vec![
        ResultRow {
            key: ResultKey::Platform,
            value: ctx.workspace.platform.id().to_string(),
        },
        ResultRow {
            key: ResultKey::RuntimeDirectory,
            value: ctx.workspace.runtime_root.display().to_string(),
        },
    ];
    if let Some(versions) = &ctx.versions {
        for version in versions {
            let key = match version.tool {
                versions::Tool::Node => ResultKey::Node,
                versions::Tool::Ffmpeg => ResultKey::Ffmpeg,
                versions::Tool::Ffprobe => ResultKey::Ffprobe,
                versions::Tool::Ytdlp => ResultKey::Ytdlp,
            };
            rows.push(ResultRow {
                key,
                value: version.text.clone(),
            });
        }
    }
    rows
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
mod tests;
