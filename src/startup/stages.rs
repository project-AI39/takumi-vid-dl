use std::collections::HashSet;

use anyhow::{anyhow, Result};
use time::OffsetDateTime;

use crate::core::progress::{Outcome, Stage};
use crate::core::state::{self, Component};
use crate::core::verify;
use crate::infra::process;
use crate::infra::workspace;
use crate::startup::context::{BootstrapContext, BootstrapPlan};
use crate::startup::{runtime, ytdlp};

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
                workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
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
                let changed: HashSet<Component> =
                    verify::compare_components(&ctx.local_tools(), &tools)
                        .into_iter()
                        .collect();
                ctx.changed.extend(changed.iter().copied());
                runtime::finalize_unchanged(&mut ctx.state, &tools, &changed, now);
                workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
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
                workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
                let installed = ctx
                    .state
                    .component(Component::Ytdlp)
                    .installed_version
                    .clone();
                let (tag, artifact) =
                    ytdlp::fetch_ytdlp(&ctx.workspace, &ctx.client, &installed).await?;
                ctx.ytdlp_current = artifact.is_none();
                if ctx.ytdlp_current {
                    ytdlp::finalize_current(&mut ctx.state, &tag, now);
                    workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
                }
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
