use std::path::Path;

use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use time::OffsetDateTime;

use crate::core::state::{self, Component, State};
use crate::core::verify;
use crate::infra::github;
use crate::infra::http;
use crate::infra::http::DownloadedFile;
use crate::infra::workspace::{self, Workspace};

const RELEASES_LATEST: &str =
    "https://api.github.com/repos/yt-dlp/yt-dlp-nightly-builds/releases/latest";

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
        .find(|value| value.name == workspace::YTDLP_SUMS)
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
        &workspace.temp_root,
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
    let temporary = workspace.temp_root.join(format!("{asset_name}.tmp"));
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

    state::mark_updated(state, Component::Ytdlp, tag, now);
    workspace::save(&workspace.state_path, state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::layout::Platform;
    use crate::core::verify::sha256_hex;
    use crate::infra::github::{Asset, Release};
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
        assert_eq!(
            github::select_asset(&release(), Platform::WindowsX64)
                .unwrap()
                .name,
            "yt-dlp.exe"
        );
    }

    #[test]
    fn ytdlp_rejects_missing_asset() {
        let mut empty = release();
        empty.assets.clear();
        assert!(github::select_asset(&empty, Platform::WindowsX64).is_err());
    }

    #[test]
    fn ytdlp_install_verifies_checksum() {
        let root = temp_root("install");
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("yt-dlp.exe");
        std::fs::write(&source, b"binary").unwrap();
        let workspace =
            crate::infra::workspace::discover(&root.join("app"), Platform::WindowsX64).unwrap();

        install_from_file(&source, &sha256_hex(b"binary"), "yt-dlp.exe", &workspace).unwrap();
        assert_eq!(
            std::fs::read(workspace.paths.ytdlp_dir.join("yt-dlp.exe")).unwrap(),
            b"binary"
        );
        assert!(
            install_from_file(&source, &sha256_hex(b"other"), "yt-dlp.exe", &workspace).is_err()
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
