use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};

use crate::platform::{runtime_asset, ytdlp_asset, Platform};

pub const RUNTIME_TAG: &str = "runtime-v1.0.0";
pub const RUNTIME_SUMS: &str = "runtime-v1.0.0-SHA256SUMS";
pub const RUNTIME_MANIFEST: &str = "runtime-v1.0.0-manifest.json";
pub const YTDLP_SUMS: &str = "SHA2-256SUMS";

#[derive(Clone, Debug)]
pub struct Preflight {
    pub root: PathBuf,
    pub platform: Platform,
    pub app_root: PathBuf,
    pub runtime_root: PathBuf,
    pub state_path: PathBuf,
    pub temp_root: PathBuf,
}

fn probe_writable(dir: &Path) -> Result<()> {
    let probe = dir.join(format!(".write-probe-{}", std::process::id()));
    std::fs::write(&probe, b"")
        .with_context(|| format!("directory is not writable: {}", dir.display()))?;
    std::fs::remove_file(&probe)
        .with_context(|| format!("probe file cannot be removed: {}", dir.display()))?;
    Ok(())
}

pub fn check(root: &Path, platform: Platform) -> Result<Preflight> {
    std::fs::create_dir_all(root)
        .with_context(|| format!("cannot create executable directory: {}", root.display()))?;
    ensure!(root.is_dir(), "executable parent is not a directory");
    probe_writable(root)?;

    let app_root = root.join(".takumi-vid-dl");
    let runtime_root = app_root.join("runtime");
    let temp_root = app_root.join("tmp");
    std::fs::create_dir_all(&runtime_root).with_context(|| {
        format!(
            "cannot create runtime directory: {}",
            runtime_root.display()
        )
    })?;
    std::fs::create_dir_all(&temp_root)
        .with_context(|| format!("cannot create temporary directory: {}", temp_root.display()))?;
    probe_writable(&app_root)?;
    probe_writable(&runtime_root)?;
    probe_writable(&temp_root)?;

    let state_path = app_root.join("bootstrap-state.json");
    if state_path.exists() {
        ensure!(state_path.is_file(), "state path is not a file");
        std::fs::read(&state_path)
            .with_context(|| format!("state file is not readable: {}", state_path.display()))?;
    }

    let runtime_asset_name = runtime_asset(platform, RUNTIME_TAG);
    let ytdlp_asset_name = ytdlp_asset(platform);
    ensure!(
        !runtime_asset_name.is_empty(),
        "runtime asset name is empty"
    );
    ensure!(!ytdlp_asset_name.is_empty(), "yt-dlp asset name is empty");
    ensure!(!RUNTIME_SUMS.is_empty(), "runtime checksum name is empty");
    ensure!(
        !RUNTIME_MANIFEST.is_empty(),
        "runtime manifest name is empty"
    );
    ensure!(!YTDLP_SUMS.is_empty(), "yt-dlp checksum name is empty");

    Ok(Preflight {
        root: root.to_path_buf(),
        platform,
        app_root,
        runtime_root,
        state_path,
        temp_root,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-preflight-{}-{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn creates_required_directories() {
        let root = temp_root("ok");
        let preflight = check(&root, Platform::WindowsX64).expect("preflight should succeed");
        assert!(preflight.root.is_dir());
        assert_eq!(preflight.app_root, root.join(".takumi-vid-dl"));
        assert_eq!(preflight.runtime_root, root.join(".takumi-vid-dl/runtime"));
        assert_eq!(preflight.temp_root, root.join(".takumi-vid-dl/tmp"));
        assert_eq!(
            preflight.state_path,
            root.join(".takumi-vid-dl/bootstrap-state.json")
        );
        assert!(preflight.runtime_root.is_dir());
        assert!(preflight.temp_root.is_dir());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn fails_for_non_directory_root() {
        let root = temp_root("bad");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("not-a-dir");
        std::fs::write(&file, b"x").unwrap();
        assert!(check(&file, Platform::LinuxX64).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
