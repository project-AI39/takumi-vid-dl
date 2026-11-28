use std::collections::HashSet;
use std::future::Future;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{anyhow, Result};
use time::OffsetDateTime;

use crate::core::progress::{
    EventSink, Outcome, Phase, ProgressEvent, ResultData, ResultKey, ResultRow, Stage, StepRef,
};
use crate::core::state::{self, Component, State};
use crate::core::verify::{self, AggregateManifest, ToolVersions};
use crate::core::versions::{self, VersionLine};
use crate::infra::http::DownloadedFile;
use crate::infra::process;
use crate::infra::workspace::{self, Workspace};
use crate::phase::{self, PhaseRunner};
use crate::{runtime, ytdlp};

#[derive(Clone, Debug)]
pub struct BootstrapPlan {
    pub runtime_needed: bool,
    pub ytdlp_needed: bool,
}

impl BootstrapPlan {
    pub fn compute(state: &crate::core::state::State, now: OffsetDateTime) -> Self {
        let runtime_needed = Component::runtime_components()
            .iter()
            .any(|component| crate::core::state::needs_check(state, *component, now));
        let ytdlp_needed = crate::core::state::needs_check(state, Component::Ytdlp, now);
        Self {
            runtime_needed,
            ytdlp_needed,
        }
    }
}

#[derive(Debug)]
pub struct BootstrapContext {
    pub state: crate::core::state::State,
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
    pub plan: BootstrapPlan,
}

impl BootstrapContext {
    pub fn new(
        state: crate::core::state::State,
        workspace: Workspace,
        client: reqwest::Client,
        plan: BootstrapPlan,
    ) -> Self {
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
            plan,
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

pub async fn run(
    sink: &impl EventSink,
    workspace: Workspace,
    state: State,
    client: reqwest::Client,
) -> Result<Vec<String>> {
    orchestrate_with(sink, workspace, state, client, &BootstrapRunner).await
}

struct BootstrapRunner;

impl PhaseRunner for BootstrapRunner {
    type Step = Stage;
    type Context = BootstrapContext;

    const PHASE: Phase = Phase::Bootstrap;

    fn steps() -> &'static [Stage] {
        &Stage::ALL
    }

    fn step_ref(step: Stage) -> StepRef {
        StepRef::Bootstrap(step)
    }

    fn run<'a>(
        &'a self,
        step: Stage,
        ctx: &'a mut BootstrapContext,
        _sink: &'a dyn EventSink,
        _partial: ResultData,
        now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        let plan = ctx.plan.clone();
        async move { Stage::execute(step, &plan, ctx, now).await }
    }
}

async fn orchestrate_with<S: EventSink, R: PhaseRunner<Context = BootstrapContext>>(
    sink: &S,
    workspace: Workspace,
    state: State,
    client: reqwest::Client,
    runner: &R,
) -> Result<Vec<String>> {
    let started = Instant::now();
    let now = OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, now);
    let mut ctx = BootstrapContext::new(state, workspace, client, plan);

    sink.emit(ProgressEvent::PhaseStarted {
        phase: Phase::Bootstrap,
    });
    let outcome = async {
        phase::run_phase(&mut ctx, runner, sink, now, |ctx| ResultData {
            rows: result_rows(ctx),
            elapsed: started.elapsed(),
        })
        .await?;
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
        Err(_) => {} // run_phase が失敗状態と部分 Result を公開済み
    }
    outcome.map(|rows| rows.iter().map(ResultRow::cli_line).collect())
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
                workspace::save(&ctx.workspace.state_path, &ctx.state)?;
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
                    .extend(verify::compare_components(&ctx.local_tools(), &tools));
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
                workspace::save(&ctx.workspace.state_path, &ctx.state)?;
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
                    process::check_all(&ctx.workspace.paths, ctx.workspace.platform).await?;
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
