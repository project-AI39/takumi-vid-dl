use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};

use crate::core::layout::{runtime_asset, ytdlp_asset, Platform, RuntimePaths};
use crate::core::state::{Component, State};

/// state ファイルを読み込む。存在しなければ既定値を返す。
pub fn load(path: &Path) -> Result<State> {
    if !path.exists() {
        return Ok(State::default());
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read state file: {}", path.display()))?;
    let mut state: State = serde_json::from_str(&text)
        .with_context(|| format!("invalid state file: {}", path.display()))?;
    ensure!(
        state.version == 1,
        "unsupported state version: {}",
        state.version
    );
    for component in Component::all() {
        state
            .components
            .entry(component.key().to_string())
            .or_default();
    }
    Ok(state)
}

/// state ファイルへ書き出す。
pub fn save(path: &Path, state: &State) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(state).context("cannot serialize state")?;
    std::fs::write(path, text)
        .with_context(|| format!("cannot write state file: {}", path.display()))?;
    Ok(())
}

pub const RUNTIME_TAG: &str = "runtime-v1.0.0";
pub const RUNTIME_SUMS: &str = "runtime-v1.0.0-SHA256SUMS";
pub const RUNTIME_MANIFEST: &str = "runtime-v1.0.0-manifest.json";
pub const YTDLP_SUMS: &str = "SHA2-256SUMS";

#[derive(Clone, Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub platform: Platform,
    pub app_root: PathBuf,
    pub runtime_root: PathBuf,
    pub paths: RuntimePaths,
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

pub fn discover(root: &Path, platform: Platform) -> Result<Workspace> {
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

    Ok(Workspace {
        root: root.to_path_buf(),
        platform,
        app_root,
        paths: RuntimePaths::new(&runtime_root),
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
            "takumi-vid-dl-workspace-{}-{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn creates_required_directories() {
        let root = temp_root("ok");
        let workspace = discover(&root, Platform::WindowsX64).expect("workspace should succeed");
        assert!(workspace.root.is_dir());
        assert_eq!(workspace.app_root, root.join(".takumi-vid-dl"));
        assert_eq!(workspace.runtime_root, root.join(".takumi-vid-dl/runtime"));
        assert_eq!(workspace.temp_root, root.join(".takumi-vid-dl/tmp"));
        assert_eq!(
            workspace.state_path,
            root.join(".takumi-vid-dl/bootstrap-state.json")
        );
        assert!(workspace.runtime_root.is_dir());
        assert!(workspace.temp_root.is_dir());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn runtime_paths_cover_all_platforms() {
        let root = Path::new("/app/.takumi-vid-dl/runtime");
        let paths = RuntimePaths::new(root);
        assert_eq!(paths.node_dir, root.join("node"));
        assert_eq!(paths.ffmpeg_dir, root.join("ffmpeg"));
        assert_eq!(paths.ytdlp_dir, root.join("yt-dlp"));
        assert_eq!(paths.manifest_path, root.join("manifest.json"));
        for platform in [
            Platform::WindowsX64,
            Platform::WindowsArm64,
            Platform::LinuxX64,
            Platform::LinuxArm64,
            Platform::MacosX64,
            Platform::MacosArm64,
        ] {
            let exe = paths.ytdlp_exe(platform);
            assert_eq!(exe.parent(), Some(paths.ytdlp_dir.as_path()));
            assert!(exe.file_name().unwrap().to_string_lossy().len() > 0);
        }
    }

    #[test]
    fn fails_for_non_directory_root() {
        let root = temp_root("bad");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let file = root.join("not-a-dir");
        std::fs::write(&file, b"x").unwrap();
        assert!(discover(&file, Platform::LinuxX64).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
