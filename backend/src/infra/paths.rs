use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use crate::core::layout::{Platform, RuntimePaths, runtime_asset, ytdlp_asset};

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
    pub run_temp_root: PathBuf,
    pub task_temp_root: PathBuf,
}

/// 既定の--paths temp: で使う、プロセス単位の中間ファイル領域。
pub fn task_temp_dir(temp_root: &Path) -> PathBuf {
    temp_root.join(format!("task-{}", std::process::id()))
}

/// パスのみを解決し、FSへの副作用を持たない。preview系から使う。
pub fn resolve_paths(root: &Path, platform: Platform) -> Result<Workspace> {
    // 純粋検証のみ行い、mkdir前に前提欠落時は失敗させる。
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

    let app_root = root.join(".takumi-vid-dl");
    let runtime_root = app_root.join("runtime");
    let temp_root = app_root.join("tmp");
    let run_temp_root = temp_root.join(format!("run-{}", std::process::id()));
    let task_temp_root = task_temp_dir(&temp_root);
    let state_path = app_root.join("bootstrap-state.json");

    Ok(Workspace {
        root: root.to_path_buf(),
        platform,
        app_root,
        paths: RuntimePaths::new(&runtime_root),
        runtime_root,
        state_path,
        temp_root,
        run_temp_root,
        task_temp_root,
    })
}

/// 実行ファイル位置から副作用なしで解決する。preview系から使う。
pub fn from_exe() -> Result<Workspace> {
    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow::anyhow!("executable has no parent directory"))?;
    let detected = crate::core::layout::detect()?;
    resolve_paths(root, detected)
}
