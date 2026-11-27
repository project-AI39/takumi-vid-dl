use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use time::OffsetDateTime;

use crate::archive;
use crate::http;
use crate::platform;
use crate::preflight::{self, Preflight};
use crate::progress::TempArtifact;
use crate::state::{self, Component, State};
use crate::verify::{self, AggregateManifest, Tools};

const RELEASE_API: &str =
    "https://api.github.com/repos/project-AI39/takumi-vid-dl/releases/tags/runtime-v1.0.0";

#[derive(Clone, Debug, Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Clone, Debug, Deserialize)]
struct Release {
    assets: Vec<ReleaseAsset>,
}

fn asset_url<'a>(release: &'a Release, name: &str) -> Result<&'a str> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .map(|asset| asset.browser_download_url.as_str())
        .ok_or_else(|| anyhow!("runtime asset not found in release: {name}"))
}

/// Runtime の manifest とチェックサムを取得し、ZIP を一時ファイルへ保存する。
pub async fn fetch_runtime(
    preflight: &Preflight,
    client: &reqwest::Client,
) -> Result<(AggregateManifest, HashMap<String, String>, TempArtifact)> {
    let release: Release = http::fetch_json(RELEASE_API, client)
        .await
        .context("failed to fetch runtime release")?;
    let zip_name = platform::runtime_asset(preflight.platform, preflight::RUNTIME_TAG);
    let zip_url = asset_url(&release, &zip_name)?;
    let sums_url = asset_url(&release, preflight::RUNTIME_SUMS)?;
    let manifest_url = asset_url(&release, preflight::RUNTIME_MANIFEST)?;

    let sums_bytes = http::download_bytes(sums_url, client, preflight::RUNTIME_SUMS).await?;
    let sums_text = String::from_utf8(sums_bytes).context("runtime checksums are not UTF-8")?;
    let sums = verify::parse_sha256sums(&sums_text)?;

    let manifest_bytes =
        http::download_bytes(manifest_url, client, preflight::RUNTIME_MANIFEST).await?;
    let manifest: AggregateManifest =
        serde_json::from_slice(&manifest_bytes).context("invalid runtime manifest")?;

    let artifact = http::download_to_file(zip_url, client, &preflight.temp_root, &zip_name).await?;
    Ok((manifest, sums, artifact))
}

/// 取得した一時ファイルのサイズとハッシュを manifest / SHA256SUMS と照合する。
pub fn verify_runtime(
    manifest: &AggregateManifest,
    sums: &HashMap<String, String>,
    artifact: &TempArtifact,
    platform: platform::Platform,
) -> Result<Tools> {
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

pub fn compare_components(local: &Tools, remote: &Tools) -> Vec<Component> {
    let mut changed = Vec::new();
    if local.node != remote.node {
        changed.push(Component::Node);
    }
    if local.ffmpeg != remote.ffmpeg {
        changed.push(Component::Ffmpeg);
    }
    if local.ffprobe != remote.ffprobe {
        changed.push(Component::Ffprobe);
    }
    changed
}

/// 一時ファイルから変更対象だけを展開する。終わったら展開先ディレクトリを返す。
pub async fn extract_staged(
    preflight: &Preflight,
    artifact: &TempArtifact,
    manifest: &AggregateManifest,
    changed: &HashSet<Component>,
) -> Result<PathBuf> {
    let temporary = preflight
        .temp_root
        .join(format!("runtime-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temporary);

    let source = artifact.path.clone();
    let destination = temporary.clone();
    let selected = changed.clone();
    tokio::task::spawn_blocking(move || archive::extract_runtime(&source, &destination, &selected))
        .await
        .context("runtime extraction task failed")??;

    if let Some(expected) = manifest
        .platforms
        .get(preflight.platform.id())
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
    preflight: &Preflight,
    temporary: &Path,
    changed: &HashSet<Component>,
    remote: &Tools,
    state: &mut State,
    now: OffsetDateTime,
) -> Result<()> {
    let local = Tools {
        node: state.component(Component::Node).installed_version.clone(),
        ffmpeg: state.component(Component::Ffmpeg).installed_version.clone(),
        ffprobe: state
            .component(Component::Ffprobe)
            .installed_version
            .clone(),
    };

    let source = temporary.to_path_buf();
    let destination = preflight.app_root.clone();
    let selected = changed.clone();
    tokio::task::spawn_blocking(move || archive::install_atomic(&source, &destination, &selected))
        .await
        .context("runtime install task failed")??;

    for component in Component::runtime_components() {
        let version = match component {
            Component::Node => &remote.node,
            Component::Ffmpeg => &remote.ffmpeg,
            Component::Ffprobe => &remote.ffprobe,
            _ => unreachable!(),
        };
        let confirmed_latest = match component {
            Component::Node => local.node == *version,
            Component::Ffmpeg => local.ffmpeg == *version,
            Component::Ffprobe => local.ffprobe == *version,
            _ => false,
        };
        if changed.contains(&component) || confirmed_latest {
            state::mark_updated(state, component, version, now);
        }
    }
    state::save(&preflight.state_path, state)
}

pub async fn remove_dir(path: &Path) {
    let target = path.to_path_buf();
    let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(&target)).await;
}

pub async fn remove_file(path: &Path) {
    let _ = tokio::fs::remove_file(path).await;
}

pub fn asset_name(preflight: &Preflight) -> String {
    platform::runtime_asset(preflight.platform, preflight::RUNTIME_TAG)
}
