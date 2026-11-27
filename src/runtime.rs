use std::collections::HashSet;
use std::future::Future;
use std::path::Path;

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use time::OffsetDateTime;
use tokio::sync::mpsc;

use crate::archive;
use crate::http;
use crate::platform;
use crate::preflight::{self, Preflight};
use crate::state::{self, Component, State};
use crate::ui::{Event, StageEvent};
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

async fn with_stage<T, F>(tx: &mpsc::Sender<Event>, label: &str, operation: F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    let _ = tx
        .send(Event::Stage(StageEvent::Started(label.to_string())))
        .await;
    match operation.await {
        Ok(value) => {
            let _ = tx
                .send(Event::Stage(StageEvent::Finished(label.to_string())))
                .await;
            Ok(value)
        }
        Err(error) => {
            let _ = tx
                .send(Event::Stage(StageEvent::Failed(
                    label.to_string(),
                    error.to_string(),
                )))
                .await;
            Err(error)
        }
    }
}

fn asset_url<'a>(release: &'a Release, name: &str) -> Result<&'a str> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .map(|asset| asset.browser_download_url.as_str())
        .ok_or_else(|| anyhow!("runtime asset not found in release: {name}"))
}

pub async fn ensure(
    preflight: &Preflight,
    state: &mut State,
    tx: &mpsc::Sender<Event>,
) -> Result<()> {
    let now = OffsetDateTime::now_utc();
    let runtime_components = Component::runtime_components();
    if !runtime_components
        .iter()
        .any(|component| state::needs_check(state, *component, now))
    {
        return Ok(());
    }

    for component in runtime_components {
        state::mark_checked(state, component, now);
    }
    state::save(&preflight.state_path, state)?;

    let (manifest, zip_bytes) =
        with_stage(tx, "Runtime download", fetch_metadata(preflight)).await?;
    let remote = with_stage(tx, "Runtime checksum", async {
        verify::validate_manifest(&manifest, preflight.platform.id(), &zip_bytes)
    })
    .await?;

    let local = Tools {
        node: state.component(Component::Node).installed_version.clone(),
        ffmpeg: state.component(Component::Ffmpeg).installed_version.clone(),
        ffprobe: state
            .component(Component::Ffprobe)
            .installed_version
            .clone(),
    };
    let changed = compare_components(&local, &remote);
    let changed_set: HashSet<Component> = changed.iter().copied().collect();

    if !changed_set.is_empty() {
        let temporary = preflight
            .temp_root
            .join(format!("runtime-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temporary);
        let extracted = with_stage(tx, "Runtime extract", async {
            archive::extract_runtime(&zip_bytes, &temporary, &changed_set)?;
            if let Some(expected) = manifest
                .platforms
                .get(preflight.platform.id())
                .and_then(|value| value.runtime_manifest_sha256.as_deref())
            {
                let inner = std::fs::read(temporary.join("runtime/manifest.json"))
                    .context("runtime manifest missing from ZIP")?;
                verify::verify_hash(&inner, expected)?;
            }
            Ok(())
        })
        .await;
        let installed = if extracted.is_ok() {
            with_stage(tx, "Runtime install", async {
                install_changed(&temporary, &preflight.app_root, &changed_set)
            })
            .await
        } else {
            extracted
        };
        let _ = std::fs::remove_dir_all(&temporary);
        installed?;
    }

    for component in runtime_components {
        let version = match component {
            Component::Node => &remote.node,
            Component::Ffmpeg => &remote.ffmpeg,
            Component::Ffprobe => &remote.ffprobe,
            _ => unreachable!(),
        };
        let confirmed_latest = local_version(&local, component) == version;
        if changed_set.contains(&component) || confirmed_latest {
            state::mark_updated(state, component, version, now);
        }
    }
    state::save(&preflight.state_path, state)?;
    Ok(())
}

fn local_version<'a>(tools: &'a Tools, component: Component) -> &'a str {
    match component {
        Component::Node => &tools.node,
        Component::Ffmpeg => &tools.ffmpeg,
        Component::Ffprobe => &tools.ffprobe,
        Component::Ytdlp => "",
    }
}

pub async fn fetch_metadata(preflight: &Preflight) -> Result<(AggregateManifest, Vec<u8>)> {
    let client = http::client();
    let release: Release = http::fetch_json(RELEASE_API, &client)
        .await
        .context("failed to fetch runtime release")?;
    let zip_name = platform::runtime_asset(preflight.platform, preflight::RUNTIME_TAG);
    let zip_url = asset_url(&release, &zip_name)?;
    let sums_url = asset_url(&release, preflight::RUNTIME_SUMS)?;
    let manifest_url = asset_url(&release, preflight::RUNTIME_MANIFEST)?;

    let sums_bytes = http::download_stream(sums_url, &client, "runtime checksums").await?;
    let sums_text = String::from_utf8(sums_bytes).context("runtime checksums are not UTF-8")?;
    let sums = verify::parse_sha256sums(&sums_text)?;

    let manifest_bytes = http::download_stream(manifest_url, &client, "runtime manifest").await?;
    let manifest: AggregateManifest =
        serde_json::from_slice(&manifest_bytes).context("invalid runtime manifest")?;

    let zip_bytes = http::download_stream(zip_url, &client, &zip_name).await?;
    let expected = sums
        .get(&zip_name)
        .ok_or_else(|| anyhow!("checksum missing for {zip_name}"))?;
    verify::verify_hash(&zip_bytes, expected)?;
    let entry = manifest
        .platforms
        .get(preflight.platform.id())
        .ok_or_else(|| anyhow!("platform missing from manifest"))?;
    verify::verify_hash(&zip_bytes, &entry.sha256)?;

    Ok((manifest, zip_bytes))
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

pub fn install_changed(temp: &Path, root: &Path, changed: &HashSet<Component>) -> Result<()> {
    archive::install_atomic(temp, root, changed)
}
