use anyhow::Result;
use time::OffsetDateTime;

use crate::core::progress::{Outcome, Stage};
use crate::infra::process;
use crate::startup::context::BootstrapContext;
use crate::startup::{runtime, ytdlp};

impl Stage {
    /// 分岐表。各腕の実体は `runtime::step_*` / `ytdlp::step_*` にある。
    /// 内部と表示の対応: `Done` → `[ OK ]`（検証済み、実体DLの有無問わず）、
    /// `Skipped` → `[ SKIP ]`（期限内かつ欠落なし）。
    /// 計画は `ctx.plan` が正本で、step側で再検出しない。
    pub async fn execute(
        stage: Stage,
        ctx: &mut BootstrapContext,
        now: OffsetDateTime,
    ) -> Result<Outcome> {
        match stage {
            Stage::OsDetection => Ok(Outcome::Done),
            Stage::RuntimeDownload => runtime::step_download(ctx, now).await,
            Stage::RuntimeChecksum => runtime::step_checksum(ctx, now).await,
            Stage::RuntimeExtract => runtime::step_extract(ctx).await,
            Stage::RuntimeInstall => runtime::step_install(ctx, now).await,
            Stage::YtdlpDownload => ytdlp::step_download(ctx, now).await,
            Stage::YtdlpInstall => ytdlp::step_install(ctx, now).await,
            Stage::VersionCheck => {
                let found =
                    process::check_all(&ctx.workspace.paths, ctx.workspace.platform).await?;
                ctx.versions = Some(found);
                Ok(Outcome::Done)
            }
        }
    }
}
