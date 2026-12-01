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
                ctx.artifacts.runtime_manifest = Some(manifest);
                ctx.artifacts.runtime_sums = Some(sums);
                ctx.artifacts.runtime_archive = Some(artifact);
                Ok(Outcome::Done)
            }
            Stage::RuntimeChecksum => {
                if !plan.runtime_needed {
                    return Ok(Outcome::Skipped);
                }
                let (Some(manifest), Some(sums), Some(artifact)) = (
                    ctx.artifacts.runtime_manifest.as_ref(),
                    ctx.artifacts.runtime_sums.as_ref(),
                    ctx.artifacts.runtime_archive.as_ref(),
                ) else {
                    return Err(anyhow::anyhow!(
                        "runtime manifest, checksums, or archive is missing"
                    ));
                };
                let tools =
                    runtime::verify_runtime(manifest, sums, artifact, ctx.workspace.platform)?;
                let changed: HashSet<Component> =
                    verify::compare_components(&ctx.local_tools(), &tools)
                        .into_iter()
                        .collect();
                ctx.artifacts.changed.extend(changed.iter().copied());
                runtime::finalize_unchanged(&mut ctx.state, &tools, &changed, now);
                workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
                ctx.artifacts.remote_tools = Some(tools);
                Ok(Outcome::Done)
            }
            Stage::RuntimeExtract => {
                if !plan.runtime_needed {
                    return Ok(Outcome::Skipped);
                }
                if ctx.artifacts.changed.is_empty() {
                    return Ok(Outcome::Skipped);
                }
                let (Some(manifest), Some(artifact)) = (
                    ctx.artifacts.runtime_manifest.as_ref(),
                    ctx.artifacts.runtime_archive.as_ref(),
                ) else {
                    return Err(anyhow::anyhow!("runtime manifest or archive is missing"));
                };
                let dir = runtime::extract_staged(
                    &ctx.workspace,
                    artifact,
                    manifest,
                    &ctx.artifacts.changed,
                )
                .await?;
                ctx.artifacts.runtime_stage_dir = Some(dir);
                Ok(Outcome::Done)
            }
            Stage::RuntimeInstall => {
                if !plan.runtime_needed {
                    return Ok(Outcome::Skipped);
                }
                if ctx.artifacts.changed.is_empty() {
                    return Ok(Outcome::Skipped);
                }
                let (Some(dir), Some(tools)) = (
                    ctx.artifacts.runtime_stage_dir.as_deref(),
                    ctx.artifacts.remote_tools.as_ref(),
                ) else {
                    return Err(anyhow::anyhow!(
                        "runtime stage directory or remote tools are missing"
                    ));
                };
                let tools = tools.clone();
                runtime::install_staged(
                    &ctx.workspace,
                    dir,
                    &ctx.artifacts.changed,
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
                ctx.artifacts.ytdlp_current = artifact.is_none();
                if ctx.artifacts.ytdlp_current {
                    ytdlp::finalize_current(&mut ctx.state, &tag, now);
                    workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
                }
                ctx.artifacts.ytdlp_artifact = artifact;
                ctx.artifacts.ytdlp_tag = Some(tag);
                Ok(Outcome::Done)
            }
            Stage::YtdlpInstall => {
                let Some(artifact) = ctx.artifacts.ytdlp_artifact.clone() else {
                    return Ok(Outcome::Skipped);
                };
                let tag = ctx
                    .artifacts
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
