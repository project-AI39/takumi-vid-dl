use std::future::Future;
use std::path::Path;

use anyhow::{anyhow, Context, Result};
use time::OffsetDateTime;
use tokio::sync::mpsc;

use crate::http;
use crate::platform::{self, Platform};
use crate::preflight::Preflight;
use crate::state::{self, Component, State};
use crate::ui::{Event, StageEvent};
use crate::verify;

const RELEASES_LATEST: &str =
    "https://api.github.com/repos/yt-dlp/yt-dlp-nightly-builds/releases/latest";

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub published_at: String,
    pub assets: Vec<Asset>,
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

pub async fn fetch_latest(client: &reqwest::Client) -> Result<Release> {
    http::fetch_json(RELEASES_LATEST, client)
        .await
        .context("failed to fetch yt-dlp nightly release")
}

pub fn select_asset(release: &Release, platform: Platform) -> Result<Asset> {
    let name = platform::ytdlp_asset(platform);
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .cloned()
        .ok_or_else(|| anyhow!("yt-dlp asset not found: {name}"))
}

pub fn install(bytes: &[u8], checksums: &str, asset_name: &str, app_root: &Path) -> Result<()> {
    let sums = verify::parse_sha256sums(checksums)
        .with_context(|| format!("invalid yt-dlp checksums for {asset_name}"))?;
    let expected = sums
        .get(asset_name)
        .ok_or_else(|| anyhow!("checksum missing for {asset_name}"))?;
    verify::verify_hash(bytes, expected)?;

    let directory = app_root.join("runtime/yt-dlp");
    std::fs::create_dir_all(&directory)?;
    let temporary = app_root.join("tmp").join(format!("{asset_name}.tmp"));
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

pub async fn ensure(
    preflight: &Preflight,
    state: &mut State,
    tx: &mpsc::Sender<Event>,
) -> Result<()> {
    let now = OffsetDateTime::now_utc();
    if !state::needs_check(state, Component::Ytdlp, now) {
        return Ok(());
    }
    state::mark_checked(state, Component::Ytdlp, now);
    state::save(&preflight.state_path, state)?;

    let client = http::client();
    let (release, asset, checksums_text, bytes) = with_stage(tx, "yt-dlp download", async {
        let release = fetch_latest(&client).await?;
        let asset = select_asset(&release, preflight.platform)?;
        let installed = &state.component(Component::Ytdlp).installed_version;
        let binary = preflight.runtime_root.join("yt-dlp").join(&asset.name);
        if installed == &release.tag_name && binary.is_file() {
            return Ok((release, asset, None, None));
        }

        let sums_asset = release
            .assets
            .iter()
            .find(|value| value.name == "SHA2-256SUMS")
            .ok_or_else(|| anyhow!("yt-dlp SHA2-256SUMS asset is missing"))?;
        let checksums = http::download_stream(
            &sums_asset.browser_download_url,
            &client,
            "yt-dlp checksums",
        )
        .await?;
        let checksums_text = String::from_utf8(checksums).context("checksums are not UTF-8")?;
        let bytes = http::download_stream(&asset.browser_download_url, &client, "yt-dlp").await?;
        Ok((release, asset, Some(checksums_text), Some(bytes)))
    })
    .await?;

    if let (Some(checksums_text), Some(bytes)) = (checksums_text, bytes) {
        with_stage(tx, "yt-dlp install", async {
            install(&bytes, &checksums_text, &asset.name, &preflight.app_root)
        })
        .await?;
    }

    state::mark_updated(state, Component::Ytdlp, &release.tag_name, now);
    state::save(&preflight.state_path, state)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify::sha256_hex;
    use std::path::PathBuf;

    fn release() -> Release {
        Release {
            tag_name: "2026.11.24.232653".into(),
            published_at: "2026-11-24T23:32:34Z".into(),
            assets: vec![
                Asset {
                    name: "yt-dlp.exe".into(),
                    browser_download_url: "https://example.test/yt-dlp.exe".into(),
                },
                Asset {
                    name: "yt-dlp_arm64.exe".into(),
                    browser_download_url: "https://example.test/yt-dlp_arm64.exe".into(),
                },
                Asset {
                    name: "SHA2-256SUMS".into(),
                    browser_download_url: "https://example.test/SHA2-256SUMS".into(),
                },
            ],
        }
    }

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-ytdlp-{}-{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn ytdlp_selects_asset_by_platform() {
        let release = release();
        assert_eq!(
            select_asset(&release, Platform::WindowsX64).unwrap().name,
            "yt-dlp.exe"
        );
        assert_eq!(
            select_asset(&release, Platform::WindowsArm64).unwrap().name,
            "yt-dlp_arm64.exe"
        );
    }

    #[test]
    fn ytdlp_rejects_missing_asset() {
        let mut release = release();
        release.assets.retain(|asset| asset.name != "yt-dlp.exe");
        assert!(select_asset(&release, Platform::WindowsX64).is_err());
    }

    #[test]
    fn ytdlp_install_verifies_checksum() {
        let root = temp_root("install");
        std::fs::create_dir_all(root.join("tmp")).unwrap();
        let bytes = b"binary";
        let checksums = format!("{}  yt-dlp.exe\n", sha256_hex(bytes));
        install(bytes, &checksums, "yt-dlp.exe", &root).unwrap();
        assert_eq!(
            std::fs::read(root.join("runtime/yt-dlp/yt-dlp.exe")).unwrap(),
            b"binary"
        );
        assert!(install(bytes, &"0".repeat(64), "yt-dlp.exe", &root).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
