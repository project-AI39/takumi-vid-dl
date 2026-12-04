use std::path::Path;

use anyhow::{Context, Result, anyhow};
use reqwest::Client;
use time::OffsetDateTime;

use crate::core::progress::Outcome;
use crate::core::state::{self, Component, State};
use crate::core::verify;
use crate::infra::github;
use crate::infra::http;
use crate::infra::http::DownloadedFile;
use crate::infra::paths::{self, Workspace};
use crate::infra::state_store;
use crate::startup::context::{BootstrapContext, BootstrapPlan};

const RELEASES_LATEST: &str =
    "https://api.github.com/repos/yt-dlp/yt-dlp-nightly-builds/releases/latest";

/// バイナリ欠落の有無。plan 確定時にだけ呼び、step側で再検出しない。
pub fn binary_missing(workspace: &Workspace) -> bool {
    !workspace.paths.ytdlp_exe(workspace.platform).is_file()
}

/// release を確認し、必要なら binary を一時ファイルへ取得してハッシュを検証する。
/// インストール済みで更新が無い場合は `None` を返す。
pub async fn fetch_ytdlp(
    workspace: &Workspace,
    client: &Client,
    installed: &str,
) -> Result<(String, Option<DownloadedFile>)> {
    let release = github::fetch(client, RELEASES_LATEST)
        .await
        .context("failed to fetch yt-dlp nightly release")?;
    let asset = github::select_asset(&release, workspace.platform)?;
    let binary = workspace.paths.ytdlp_exe(workspace.platform);
    if installed == release.tag_name && binary.is_file() {
        return Ok((release.tag_name, None));
    }

    let sums_asset = release
        .assets
        .iter()
        .find(|value| value.name == paths::YTDLP_SUMS)
        .ok_or_else(|| anyhow!("yt-dlp SHA2-256SUMS asset is missing"))?;
    let checksums = http::download_bytes(&sums_asset.browser_download_url, client).await?;
    let checksums_text = String::from_utf8(checksums).context("checksums are not UTF-8")?;
    let sums = verify::parse_sha256sums(&checksums_text)?;
    let expected = sums
        .get(&asset.name)
        .ok_or_else(|| anyhow!("checksum missing for {}", asset.name))?;

    let artifact = http::download_to_file(
        &asset.browser_download_url,
        client,
        &workspace.run_temp_root,
        &asset.name,
    )
    .await?;
    anyhow::ensure!(
        artifact.sha256.eq_ignore_ascii_case(expected),
        "SHA-256 mismatch for {}: expected {expected}, got {}",
        asset.name,
        artifact.sha256
    );
    Ok((release.tag_name, Some(artifact)))
}

/// リリース側と同一版だと確認できたときに state を確定する。
/// 成功確定時に呼ぶ。失敗時は呼ばず、次回起動で再試行できるようにする。
pub fn finalize_current(state: &mut State, tag: &str, now: OffsetDateTime) {
    state::mark_checked(state, Component::Ytdlp, now);
    state::mark_updated(state, Component::Ytdlp, tag, now);
}

pub fn install_from_file(
    path: &Path,
    expected: &str,
    asset_name: &str,
    workspace: &Workspace,
) -> Result<()> {
    let bytes = std::fs::read(path).context("cannot read downloaded yt-dlp")?;
    verify::verify_hash(&bytes, expected)?;

    let directory = &workspace.paths.ytdlp_dir;
    std::fs::create_dir_all(directory)?;
    std::fs::create_dir_all(&workspace.run_temp_root)?;
    let temporary = workspace.run_temp_root.join(format!("{asset_name}.tmp"));
    std::fs::write(&temporary, bytes)?;
    let destination = directory.join(asset_name);
    if destination.exists() {
        std::fs::remove_file(&destination)?;
    }
    std::fs::rename(&temporary, &destination)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&destination, std::fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

pub async fn install_ytdlp(
    workspace: &Workspace,
    artifact: &DownloadedFile,
    state: &mut State,
    tag: &str,
    now: OffsetDateTime,
) -> Result<()> {
    let source = artifact.path.clone();
    let name = artifact.name.clone();
    let hash = artifact.sha256.clone();
    let target = workspace.clone();
    tokio::task::spawn_blocking(move || install_from_file(&source, &hash, &name, &target))
        .await
        .context("yt-dlp install task failed")??;

    state::mark_checked(state, Component::Ytdlp, now);
    state::mark_updated(state, Component::Ytdlp, tag, now);
    state_store::save_async(&workspace.state_path, state).await
}

/// 各 Stage 腕の実体。`stages.rs` は分岐表だけを持ち、保存タイミングはここで保つ。
/// 失敗時は `last_checked_at` を進めず、次回起動で再試行する。
/// 計画は `BootstrapPlan::compute` で確定済みで、step側で欠落を再検出しない。
pub async fn step_download(
    ctx: &mut BootstrapContext,
    plan: &BootstrapPlan,
    now: OffsetDateTime,
) -> Result<Outcome> {
    if !plan.ytdlp_needed() {
        return Ok(Outcome::Skipped);
    }
    let installed = ctx
        .state
        .component(Component::Ytdlp)
        .installed_version
        .clone();
    let (tag, artifact) = fetch_ytdlp(&ctx.workspace, &ctx.client, &installed).await?;
    ctx.artifacts.ytdlp_current = artifact.is_none();
    if ctx.artifacts.ytdlp_current {
        finalize_current(&mut ctx.state, &tag, now);
        state_store::save_async(&ctx.workspace.state_path, &ctx.state).await?;
    }
    ctx.artifacts.ytdlp_artifact = artifact;
    ctx.artifacts.ytdlp_tag = Some(tag);
    Ok(Outcome::Done)
}

pub async fn step_install(ctx: &mut BootstrapContext, now: OffsetDateTime) -> Result<Outcome> {
    let Some(artifact) = ctx.artifacts.ytdlp_artifact.clone() else {
        return Ok(Outcome::Skipped);
    };
    let tag = ctx
        .artifacts
        .ytdlp_tag
        .clone()
        .ok_or_else(|| anyhow!("yt-dlp release tag is missing"))?;
    install_ytdlp(&ctx.workspace, &artifact, &mut ctx.state, &tag, now).await?;
    Ok(Outcome::Done)
}
