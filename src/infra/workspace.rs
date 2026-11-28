use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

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

/// async タスクから state を保存する。同期 fs を描画スレッドから追い出す。
pub async fn save_async(path: &Path, state: &State) -> Result<()> {
    let path = path.to_path_buf();
    let state = state.clone();
    tokio::task::spawn_blocking(move || save(&path, &state))
        .await
        .context("state save task failed")?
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
    pub run_temp_root: PathBuf,
}

fn probe_writable(dir: &Path) -> Result<()> {
    let probe = dir.join(format!(".write-probe-{}", std::process::id()));
    std::fs::write(&probe, b"")
        .with_context(|| format!("directory is not writable: {}", dir.display()))?;
    std::fs::remove_file(&probe)
        .with_context(|| format!("probe file cannot be removed: {}", dir.display()))?;
    Ok(())
}

fn run_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_nanos())
        .unwrap_or(0);
    format!("run-{}-{}", std::process::id(), nanos)
}

fn move_entry(source: &Path, destination: &Path) -> Result<()> {
    ensure!(
        !destination.exists(),
        "migration target already exists: {}",
        destination.display()
    );
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create migration directory: {}", parent.display()))?;
    }
    if source.is_dir() {
        match std::fs::rename(source, destination) {
            Ok(()) => return Ok(()),
            Err(_) => {
                std::fs::create_dir_all(destination)?;
                for entry in std::fs::read_dir(source).with_context(|| {
                    format!("cannot read legacy directory: {}", source.display())
                })? {
                    let entry = entry?;
                    move_entry(&entry.path(), &destination.join(entry.file_name()))?;
                }
                std::fs::remove_dir(source)?;
            }
        }
    } else {
        match std::fs::rename(source, destination) {
            Ok(()) => {}
            Err(_) => {
                std::fs::copy(source, destination).with_context(|| {
                    format!(
                        "cannot migrate file from {} to {}",
                        source.display(),
                        destination.display()
                    )
                })?;
                std::fs::remove_file(source)?;
            }
        }
    }
    Ok(())
}

fn migrate_legacy(root: &Path, runtime_root: &Path) -> Result<()> {
    let legacy_runtime = root.join("runtime");
    if legacy_runtime.is_dir() {
        for entry in std::fs::read_dir(&legacy_runtime)
            .with_context(|| format!("cannot read legacy runtime: {}", legacy_runtime.display()))?
        {
            let entry = entry?;
            move_entry(&entry.path(), &runtime_root.join(entry.file_name()))?;
        }
        std::fs::remove_dir(&legacy_runtime)?;
    }

    let legacy_ytdlp = root.join("yt-dlp");
    if legacy_ytdlp.is_dir() {
        let target = runtime_root.join("yt-dlp");
        std::fs::create_dir_all(&target)?;
        for entry in std::fs::read_dir(&legacy_ytdlp)
            .with_context(|| format!("cannot read legacy yt-dlp: {}", legacy_ytdlp.display()))?
        {
            let entry = entry?;
            move_entry(&entry.path(), &target.join(entry.file_name()))?;
        }
        std::fs::remove_dir(&legacy_ytdlp)?;
    }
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
    migrate_legacy(root, &runtime_root)?;

    let run_temp_root = temp_root.join(run_id());
    std::fs::create_dir_all(&run_temp_root)
        .with_context(|| format!("cannot create run directory: {}", run_temp_root.display()))?;
    probe_writable(&run_temp_root)?;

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
        run_temp_root,
    })
}
