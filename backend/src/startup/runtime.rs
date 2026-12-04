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
use crate::infra::paths::{self, Workspace};
use crate::infra::state_store;
use crate::startup::context::{BootstrapContext, BootstrapPlan};

const RELEASE_API: &str =
    "https://api.github.com/repos/project-AI39/takumi-vid-dl/releases/tags/runtime-v1.0.0";

/// 配置済みバイナリの存在確認。バージョン一致でも欠落は更新対象にする。
pub fn missing_components(workspace: &Workspace) -> HashSet<Component> {
    let suffix = crate::core::layout::RuntimePaths::exe_suffix();
    let mut missing = HashSet::new();
    if !workspace
        .paths
        .node_dir
        .join(format!("node{suffix}"))
        .is_file()
    {
        missing.insert(Component::Node);
    }
    if !workspace
        .paths
        .ffmpeg_dir
        .join(format!("ffmpeg{suffix}"))
        .is_file()
    {
        missing.insert(Component::Ffmpeg);
    }
    if !workspace
        .paths
        .ffmpeg_dir
        .join(format!("ffprobe{suffix}"))
        .is_file()
    {
        missing.insert(Component::Ffprobe);
    }
    missing
}

/// Runtime のメタ情報だけを取得し、ZIP は取得しない。同一版なら通信は数KBで済む。
pub async fn fetch_metadata(
    workspace: &Workspace,
    client: &reqwest::Client,
) -> Result<(
    AggregateManifest,
    HashMap<String, String>,
    ToolVersions,
    String,
    String,
)> {
    let release: Release = github::fetch(client, RELEASE_API)
        .await
        .context("failed to fetch runtime release")?;
    let zip_name = layout::runtime_asset(workspace.platform, paths::RUNTIME_TAG);
    let zip_url = github::asset_url(&release, &zip_name)?.to_string();
    let sums_url = github::asset_url(&release, paths::RUNTIME_SUMS)?;
    let manifest_url = github::asset_url(&release, paths::RUNTIME_MANIFEST)?;

    let sums_bytes = http::download_bytes(sums_url, client).await?;
    let sums_text = String::from_utf8(sums_bytes).context("runtime checksums are not UTF-8")?;
    let sums = verify::parse_sha256sums(&sums_text)?;

    let manifest_bytes = http::download_bytes(manifest_url, client).await?;
    let manifest: AggregateManifest =
        serde_json::from_slice(&manifest_bytes).context("invalid runtime manifest")?;

    let info = manifest
        .platforms
        .get(workspace.platform.id())
        .ok_or_else(|| {
            anyhow!(
                "platform missing from manifest: {}",
                workspace.platform.id()
            )
        })?;
    // 集約 manifest の記述と SHA256SUMS ファイルを突き合わせ、不正な manifest での
    // 更新隠し（ダウングレード隠蔽）を検出する。ZIP 実体が無くても検証できる。
    let sums_hash = sums
        .get(&zip_name)
        .ok_or_else(|| anyhow!("checksum missing for {}", zip_name))?;
    anyhow::ensure!(
        sums_hash.eq_ignore_ascii_case(&info.sha256),
        "manifest/sums mismatch for {zip_name}"
    );
    anyhow::ensure!(
        !info.tools.node.is_empty(),
        "manifest node version is empty"
    );
    anyhow::ensure!(
        !info.tools.ffmpeg.is_empty(),
        "manifest ffmpeg version is empty"
    );
    anyhow::ensure!(
        !info.tools.ffprobe.is_empty(),
        "manifest ffprobe version is empty"
    );
    let tools = info.tools.clone();
    Ok((manifest, sums, tools, zip_name, zip_url))
}

/// ZIP 実体だけを取得する。メタ情報で変更ありと確定した時だけ呼ぶ。
pub async fn fetch_archive(
    workspace: &Workspace,
    client: &reqwest::Client,
    zip_url: &str,
    zip_name: &str,
) -> Result<DownloadedFile> {
    http::download_to_file(zip_url, client, &workspace.run_temp_root, zip_name).await
}

/// リモートと同一版だったコンポーネントの `last_updated_at` を進める。
/// 成功確定時に呼ぶ。失敗時は呼ばず、次回起動で再試行できるようにする。
/// `last_checked_at` も同時に進め、早期の mark_checked は行わない。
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
        state::mark_checked(state, component, now);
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
            state::mark_checked(state, component, now);
            state::mark_updated(state, component, version, now);
        }
    }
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
    if !plan.runtime_needed() {
        return Ok(Outcome::Skipped);
    }
    // メタ情報のみ先に取得する。同一版・欠落なしなら ZIP(221MB) を落とさない。
    // 欠落は plan 確定済み（`ctx.plan.runtime.missing`）で、ここで再検出しない。
    let (manifest, sums, remote, zip_name, zip_url) =
        fetch_metadata(&ctx.workspace, &ctx.client).await?;
    let mut changed: HashSet<Component> = verify::compare_components(&ctx.local_tools(), &remote)
        .into_iter()
        .collect();
    changed.extend(ctx.plan.runtime.missing.iter().copied());
    ctx.artifacts.runtime_manifest = Some(manifest);
    ctx.artifacts.runtime_sums = Some(sums);
    ctx.artifacts.remote_tools = Some(remote.clone());
    ctx.artifacts.changed.extend(changed.iter().copied());
    if changed.is_empty() {
        finalize_unchanged(&mut ctx.state, &remote, &changed, now);
        state_store::save_async(&ctx.workspace.state_path, &ctx.state).await?;
        return Ok(Outcome::Done);
    }
    let artifact = fetch_archive(&ctx.workspace, &ctx.client, &zip_url, &zip_name).await?;
    ctx.artifacts.runtime_archive = Some(artifact);
    Ok(Outcome::Done)
}

pub async fn step_checksum(
    ctx: &mut BootstrapContext,
    _plan: &BootstrapPlan,
    now: OffsetDateTime,
) -> Result<Outcome> {
    let Some(artifact) = ctx.artifacts.runtime_archive.as_ref() else {
        // メタ情報のみで確定済み（同一版）か、download が SKIP の場合。
        return Ok(Outcome::Skipped);
    };
    let (Some(manifest), Some(sums)) = (
        ctx.artifacts.runtime_manifest.as_ref(),
        ctx.artifacts.runtime_sums.as_ref(),
    ) else {
        return Err(anyhow!("runtime manifest or checksums are missing"));
    };
    let tools = verify_runtime(manifest, sums, artifact, ctx.workspace.platform)?;
    // 欠落は plan 確定済みで、ここで再検出しない。
    let changed: HashSet<Component> = verify::compare_components(&ctx.local_tools(), &tools)
        .into_iter()
        .chain(ctx.plan.runtime.missing.iter().copied())
        .collect();
    ctx.artifacts.changed.extend(changed.iter().copied());
    finalize_unchanged(&mut ctx.state, &tools, &changed, now);
    state_store::save_async(&ctx.workspace.state_path, &ctx.state).await?;
    ctx.artifacts.remote_tools = Some(tools);
    Ok(Outcome::Done)
}

pub async fn step_extract(ctx: &mut BootstrapContext, _plan: &BootstrapPlan) -> Result<Outcome> {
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
    _plan: &BootstrapPlan,
    now: OffsetDateTime,
) -> Result<Outcome> {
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
