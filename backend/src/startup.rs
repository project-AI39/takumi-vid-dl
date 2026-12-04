pub mod context;
pub mod runtime;
pub mod stages;
pub mod ytdlp;

use std::time::Instant;

use anyhow::Result;
use time::OffsetDateTime;

use crate::core::model::Stage;
use crate::core::progress::{
    Completion, EventSink, Outcome, ProgressEvent, ResultData, ResultKey, ResultRow,
};
use crate::core::state::State;
use crate::core::versions;
use crate::infra::paths::Workspace;

pub use context::{BootstrapContext, BootstrapPlan};

/// 開始・確定・fail-fast・未実行段階の halt を発行する。
/// 対象は常に `Stage::ALL` で、注入点を持たない。
async fn run_steps(
    ctx: &mut BootstrapContext,
    sink: &dyn EventSink,
    started: Instant,
) -> Result<()> {
    for step in Stage::ALL {
        let before = ResultData {
            rows: result_rows(ctx),
            elapsed: started.elapsed(),
        };
        sink.emit(ProgressEvent::StepStarted { step });
        // 計画の正本は `ctx.plan`。step側で再検出せず、cloneもしない。
        let now = ctx.now;
        let outcome = Stage::execute(step, ctx, now).await;
        match outcome {
            Ok(Outcome::Done) => sink.emit(ProgressEvent::StepCompleted {
                step,
                completion: Completion::Success,
            }),
            Ok(Outcome::Skipped) => sink.emit(ProgressEvent::StepCompleted {
                step,
                completion: Completion::Skipped,
            }),
            Err(error) => {
                let message = error.to_string();
                let elapsed = before.elapsed;
                sink.emit(ProgressEvent::StepCompleted {
                    step,
                    completion: Completion::Failed(message.clone()),
                });
                for row in before.rows {
                    sink.emit(ProgressEvent::ResultRow { row });
                }
                sink.emit(ProgressEvent::Failed { message });
                let index = Stage::ALL
                    .iter()
                    .position(|candidate| *candidate == step)
                    .expect("step must be registered");
                for rest in Stage::ALL.iter().skip(index + 1) {
                    sink.emit(ProgressEvent::StepCompleted {
                        step: *rest,
                        completion: Completion::Aborted,
                    });
                }
                sink.emit(ProgressEvent::Finished { elapsed });
                return Err(error);
            }
        }
    }
    Ok(())
}

pub async fn run(
    sink: &impl EventSink,
    workspace: Workspace,
    state: State,
    client: reqwest::Client,
) -> Result<()> {
    orchestrate_with(sink, workspace, state, client).await
}

async fn orchestrate_with(
    sink: &dyn EventSink,
    workspace: Workspace,
    state: State,
    client: reqwest::Client,
) -> Result<()> {
    let started = Instant::now();
    let now = OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, &workspace, now);
    // 同時起動した別プロセスの配置と混ざらないよう、全体をロックで直列化する。
    // ロック取得の前に run_temp だけ作り、配置自体はロック内で行う。
    let _lock = crate::infra::lock::BootstrapLock::acquire(&workspace.app_root).await?;
    crate::infra::fs_setup::ensure_run_temp(&workspace)?;
    let mut ctx = BootstrapContext::new(state, workspace, client, plan, now);

    let outcome = run_steps(&mut ctx, sink, started).await;

    // 成功・失敗のどちらでも一時成果物を片付ける。
    cleanup(&ctx).await;

    if let Ok(()) = &outcome {
        for row in result_rows(&ctx) {
            sink.emit(ProgressEvent::ResultRow { row });
        }
        sink.emit(ProgressEvent::Finished {
            elapsed: started.elapsed(),
        });
    } // run_steps が失敗状態と部分 Result を公開済み
    outcome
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
        ResultRow {
            key: ResultKey::YtdlpDirectory,
            value: ctx.workspace.paths.ytdlp_dir.display().to_string(),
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
            // 表示時の切り詰めは `ResultRow::display_value` 側に一本化し、
            // ここでは取得値を素通しにする。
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

async fn cleanup(ctx: &BootstrapContext) {
    remove_dir(&ctx.workspace.run_temp_root).await;
}

#[cfg(test)]
mod tests;
