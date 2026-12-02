use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow};
use time::OffsetDateTime;

use crate::core::layout;
use crate::core::progress::Outcome;
use crate::core::state::{self, Component, State};
use crate::core::verify::{self, AggregateManifest, ToolVersions};
use crate::infra::github::{self, Release};
use crate::infra::http;
use crate::infra::http::DownloadedFile;
use crate::infra::install;
use crate::infra::workspace::{self, Workspace};
use crate::startup::context::{BootstrapContext, BootstrapPlan};

const RELEASE_API: &str =
    "https://api.github.com/repos/project-AI39/takumi-vid-dl/releases/tags/runtime-v1.0.0";

/// Runtime の manifest とチェックサムを取得し、ZIP を一時ファイルへ保存する。
pub async fn fetch_runtime(
    workspace: &Workspace,
    client: &reqwest::Client,
) -> Result<(AggregateManifest, HashMap<String, String>, DownloadedFile)> {
    let release: Release = github::fetch(client, RELEASE_API)
        .await
        .context("failed to fetch runtime release")?;
    let zip_name = layout::runtime_asset(workspace.platform, workspace::RUNTIME_TAG);
    let zip_url = github::asset_url(&release, &zip_name)?;
    let sums_url = github::asset_url(&release, workspace::RUNTIME_SUMS)?;
    let manifest_url = github::asset_url(&release, workspace::RUNTIME_MANIFEST)?;

    let sums_bytes = http::download_bytes(sums_url, client).await?;
    let sums_text = String::from_utf8(sums_bytes).context("runtime checksums are not UTF-8")?;
    let sums = verify::parse_sha256sums(&sums_text)?;

    let manifest_bytes = http::download_bytes(manifest_url, client).await?;
    let manifest: AggregateManifest =
        serde_json::from_slice(&manifest_bytes).context("invalid runtime manifest")?;

    let artifact =
        http::download_to_file(zip_url, client, &workspace.run_temp_root, &zip_name).await?;
    Ok((manifest, sums, artifact))
}

/// リモートと同一版だったコンポーネントの `last_updated_at` を進める。
/// 新版のコンポーネントは配置成功後にのみ確定するため、ここでは対象外とする。
pub fn finalize_unchanged(
    state: &mut State,
    tools: &ToolVersions,
    changed: &HashSet<Component>,
    now: OffsetDateTime,
) {
    for component in Component::runtime_components() {
        if changed.contains(&component) {
            continue;
        }
        let version = match component {
            Component::Node => &tools.node,
            Component::Ffmpeg => &tools.ffmpeg,
            Component::Ffprobe => &tools.ffprobe,
            _ => unreachable!(),
        };
        state::mark_updated(state, component, version, now);
    }
}

/// 取得した一時ファイルのサイズとハッシュを manifest / SHA256SUMS と照合する。
pub fn verify_runtime(
    manifest: &AggregateManifest,
    sums: &HashMap<String, String>,
    artifact: &DownloadedFile,
    platform: layout::Platform,
) -> Result<ToolVersions> {
    let expected = sums
        .get(&artifact.name)
        .ok_or_else(|| anyhow!("checksum missing for {}", artifact.name))?;
    anyhow::ensure!(
        artifact.sha256.eq_ignore_ascii_case(expected),
        "SHA-256 mismatch: expected {expected}, got {}",
        artifact.sha256
    );
    let size = std::fs::metadata(&artifact.path)
        .with_context(|| format!("cannot stat {}", artifact.path.display()))?
        .len();
    verify::validate_manifest_info(manifest, platform.id(), size, &artifact.sha256)
}

/// 一時ファイルから変更対象だけを展開する。終わったら展開先ディレクトリを返す。
pub async fn extract_staged(
    workspace: &Workspace,
    artifact: &DownloadedFile,
    manifest: &AggregateManifest,
    changed: &HashSet<Component>,
) -> Result<PathBuf> {
    let temporary = workspace
        .run_temp_root
        .join(format!("runtime-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temporary);

    let source = artifact.path.clone();
    let destination = temporary.clone();
    let selected = changed.clone();
    tokio::task::spawn_blocking(move || install::extract_runtime(&source, &destination, &selected))
        .await
        .context("runtime extraction task failed")??;

    if let Some(expected) = manifest
        .platforms
        .get(workspace.platform.id())
        .and_then(|value| value.runtime_manifest_sha256.as_deref())
    {
        let inner = std::fs::read(temporary.join("runtime/manifest.json"))
            .context("runtime manifest missing from ZIP")?;
        verify::verify_hash(&inner, expected)?;
    }
    Ok(temporary)
}

/// 展開結果を配置し、状態を更新する。
pub async fn install_staged(
    workspace: &Workspace,
    temporary: &Path,
    changed: &HashSet<Component>,
    remote: &ToolVersions,
    state: &mut State,
    now: OffsetDateTime,
) -> Result<()> {
    let source = temporary.to_path_buf();
    let destination = workspace.app_root.clone();
    let run_temp_root = workspace.run_temp_root.clone();
    let selected = changed.clone();
    tokio::task::spawn_blocking(move || {
        install::install_atomic(&source, &destination, &run_temp_root, &selected)
    })
    .await
    .context("runtime install task failed")??;

    for component in Component::runtime_components() {
        let version = match component {
            Component::Node => &remote.node,
            Component::Ffmpeg => &remote.ffmpeg,
            Component::Ffprobe => &remote.ffprobe,
            _ => unreachable!(),
        };
        if changed.contains(&component) {
            state::mark_updated(state, component, version, now);
        }
    }
    workspace::save_async(&workspace.state_path, state).await
}

/// 各 Stage 腕の実体。`stages.rs` は分岐表だけを持ち、保存タイミングはここで保つ。
pub async fn step_download(
    ctx: &mut BootstrapContext,
    plan: &BootstrapPlan,
    now: OffsetDateTime,
) -> Result<Outcome> {
    if !plan.runtime_needed {
        return Ok(Outcome::Skipped);
    }
    for component in Component::runtime_components() {
        state::mark_checked(&mut ctx.state, component, now);
    }
    workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
    let (manifest, sums, artifact) = fetch_runtime(&ctx.workspace, &ctx.client).await?;
    ctx.artifacts.runtime_manifest = Some(manifest);
    ctx.artifacts.runtime_sums = Some(sums);
    ctx.artifacts.runtime_archive = Some(artifact);
    Ok(Outcome::Done)
}

pub async fn step_checksum(
    ctx: &mut BootstrapContext,
    plan: &BootstrapPlan,
    now: OffsetDateTime,
) -> Result<Outcome> {
    if !plan.runtime_needed {
        return Ok(Outcome::Skipped);
    }
    let (Some(manifest), Some(sums), Some(artifact)) = (
        ctx.artifacts.runtime_manifest.as_ref(),
        ctx.artifacts.runtime_sums.as_ref(),
        ctx.artifacts.runtime_archive.as_ref(),
    ) else {
        return Err(anyhow!(
            "runtime manifest, checksums, or archive is missing"
        ));
    };
    let tools = verify_runtime(manifest, sums, artifact, ctx.workspace.platform)?;
    let changed: HashSet<Component> = verify::compare_components(&ctx.local_tools(), &tools)
        .into_iter()
        .collect();
    ctx.artifacts.changed.extend(changed.iter().copied());
    finalize_unchanged(&mut ctx.state, &tools, &changed, now);
    workspace::save_async(&ctx.workspace.state_path, &ctx.state).await?;
    ctx.artifacts.remote_tools = Some(tools);
    Ok(Outcome::Done)
}

pub async fn step_extract(ctx: &mut BootstrapContext, plan: &BootstrapPlan) -> Result<Outcome> {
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
        return Err(anyhow!("runtime manifest or archive is missing"));
    };
    let dir = extract_staged(&ctx.workspace, artifact, manifest, &ctx.artifacts.changed).await?;
    ctx.artifacts.runtime_stage_dir = Some(dir);
    Ok(Outcome::Done)
}

pub async fn step_install(
    ctx: &mut BootstrapContext,
    plan: &BootstrapPlan,
    now: OffsetDateTime,
) -> Result<Outcome> {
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
        return Err(anyhow!(
            "runtime stage directory or remote tools are missing"
        ));
    };
    let tools = tools.clone();
    install_staged(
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
