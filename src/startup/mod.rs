pub mod context;
pub mod runtime;
pub mod stages;
pub mod ytdlp;

use std::future::Future;
use std::time::Instant;

use anyhow::Result;
use time::OffsetDateTime;

use crate::core::progress::{
    EventSink, Outcome, Phase, ProgressEvent, ResultData, ResultKey, ResultRow, Stage, StepRef,
};
use crate::core::state::State;
use crate::core::versions;
use crate::infra::workspace::Workspace;
use crate::phase::{self, PhaseRunner};

pub use context::{BootstrapContext, BootstrapPlan};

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

async fn remove_dir(path: &std::path::Path) {
    let target = path.to_path_buf();
    let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(&target)).await;
}

async fn remove_file(path: &std::path::Path) {
    let _ = tokio::fs::remove_file(path).await;
}

async fn cleanup(ctx: &BootstrapContext) {
    if let Some(dir) = &ctx.runtime_stage_dir {
        remove_dir(dir).await;
    }
    if let Some(artifact) = &ctx.runtime_archive {
        remove_file(&artifact.path).await;
    }
    if let Some(artifact) = &ctx.ytdlp_artifact {
        remove_file(&artifact.path).await;
    }
}

#[cfg(test)]
mod tests;
