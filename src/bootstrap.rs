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
    let started = Instant::now();
    let now = OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, now);
    let client = http::client();
    let mut ctx = BootstrapContext::new(state, preflight, client);

    let outcome = async {
        for stage in Stage::ALL {
            let partial = ResultData {
                lines: result_lines(&ctx),
                elapsed: started.elapsed(),
            };
            let operation = Stage::execute(stage, &plan, &mut ctx, now);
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
    use crate::state::State;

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
        let root = std::env::temp_dir().join(format!("bootstrap-cleanup-{}", std::process::id()));
        let preflight = preflight::check(&root, platform::detect().unwrap()).unwrap();
        let artifact_path = preflight.temp_root.join("runtime-test.zip");
        std::fs::write(&artifact_path, b"zip").unwrap();

        let mut ctx = BootstrapContext::new(State::default(), preflight, http::client());
        ctx.runtime_archive = Some(crate::progress::TempArtifact {
            path: artifact_path.clone(),
            name: "runtime-test.zip".into(),
            sha256: "00".into(),
        });
        cleanup(&ctx).await;
        assert!(!artifact_path.exists());
        std::fs::remove_dir_all(&root).unwrap();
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
