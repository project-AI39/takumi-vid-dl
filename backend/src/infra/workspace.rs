use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use crate::core::layout::{Platform, RuntimePaths, runtime_asset, ytdlp_asset};
use crate::core::state::{Component, State};

/// state ファイルを読み込む。存在しなければ既定値を返す。
/// 破損・未知版の場合は現ファイルを `.corrupt-<pid>` へ退避し、既定値から再開する。
pub fn load(path: &Path) -> Result<State> {
    if !path.exists() {
        return Ok(State::default());
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read state file: {}", path.display()))?;
    let parsed: Result<State, _> = serde_json::from_str(&text);
    let mut state = match parsed {
        Ok(state) => state,
        Err(_) => {
            backup_corrupt(path)?;
            return Ok(State::default());
        }
    };
    if state.version != 1 {
        backup_corrupt(path)?;
        return Ok(State::default());
    }
    for component in Component::all() {
        state.components.entry(component).or_default();
    }
    Ok(state)
}

fn backup_corrupt(path: &Path) -> Result<()> {
    let backup = path.with_extension(format!("corrupt-{}", std::process::id()));
    let _ = std::fs::remove_file(&backup);
    std::fs::rename(path, &backup)
        .with_context(|| format!("cannot back up corrupt state: {}", path.display()))?;
    Ok(())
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
    pub task_temp_root: PathBuf,
}

fn probe_writable(dir: &Path) -> Result<()> {
    let probe = dir.join(format!(".write-probe-{}", std::process::id()));
    std::fs::write(&probe, b"")
        .with_context(|| format!("directory is not writable: {}", dir.display()))?;
    std::fs::remove_file(&probe)
        .with_context(|| format!("probe file cannot be removed: {}", dir.display()))?;
    Ok(())
}

/// 終了済みプロセスが残した `run-*` / `task-*` だけを片付ける。
/// 名前は現行の `<pid>` と旧形式の `<pid>-<nanos>` の両方に対応する。
fn remove_stale_runs(temp_root: &Path) {
    use crate::infra::process::process_alive;
    let Ok(entries) = std::fs::read_dir(temp_root) else {
        return;
    };
    let current = std::process::id();
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        let Some(id) = name
            .strip_prefix("run-")
            .or_else(|| name.strip_prefix("task-"))
        else {
            continue;
        };
        let Some(pid) = id
            .split('-')
            .next()
            .and_then(|part| part.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == current || process_alive(pid) {
            continue;
        }
        let path = entry.path();
        let removed = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        // 削除できないものは次の起動に委ねる。
        let _ = removed;
    }
}

/// 既定の--paths temp: で使う、プロセス単位の中間ファイル領域。
pub fn task_temp_dir(temp_root: &Path) -> PathBuf {
    temp_root.join(format!("task-{}", std::process::id()))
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

/// `resolve_paths` で得た配置に副作用（mkdir・probe・移行・掃除）を適用する。
pub fn ensure_dirs(workspace: &Workspace) -> Result<()> {
    let root = &workspace.root;
    let runtime_root = &workspace.runtime_root;
    let temp_root = &workspace.temp_root;

    std::fs::create_dir_all(root)
        .with_context(|| format!("cannot create executable directory: {}", root.display()))?;
    ensure!(root.is_dir(), "executable parent is not a directory");
    probe_writable(root)?;

    std::fs::create_dir_all(runtime_root).with_context(|| {
        format!(
            "cannot create runtime directory: {}",
            runtime_root.display()
        )
    })?;
    std::fs::create_dir_all(temp_root)
        .with_context(|| format!("cannot create temporary directory: {}", temp_root.display()))?;
    probe_writable(&workspace.app_root)?;
    probe_writable(runtime_root)?;
    probe_writable(temp_root)?;
    migrate_legacy(root, runtime_root)?;

    remove_stale_runs(temp_root);

    if workspace.state_path.exists() {
        ensure!(workspace.state_path.is_file(), "state path is not a file");
        std::fs::read(&workspace.state_path).with_context(|| {
            format!(
                "state file is not readable: {}",
                workspace.state_path.display()
            )
        })?;
    }
    Ok(())
}

pub fn discover(root: &Path, platform: Platform) -> Result<Workspace> {
    let workspace = resolve_paths(root, platform)?;
    ensure_dirs(&workspace)?;
    Ok(workspace)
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

/// 実行ファイル位置から副作用ありで解決する。bootstrap・実行系から使う。
pub fn discover_from_exe() -> Result<Workspace> {
    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow::anyhow!("executable has no parent directory"))?;
    let detected = crate::core::layout::detect()?;
    discover(root, detected)
}

impl Workspace {
    /// 一時ディレクトリを実際に使う直前に作成する。
    pub fn ensure_run_temp(&self) -> Result<()> {
        std::fs::create_dir_all(&self.run_temp_root).with_context(|| {
            format!(
                "cannot create run directory: {}",
                self.run_temp_root.display()
            )
        })?;
        probe_writable(&self.run_temp_root)
    }

    /// ダウンロード直前に中間ファイル領域を空の状態で用意する。
    pub fn prepare_task_temp(&self) -> Result<()> {
        if self.task_temp_root.exists() {
            std::fs::remove_dir_all(&self.task_temp_root).with_context(|| {
                format!(
                    "cannot clear task directory: {}",
                    self.task_temp_root.display()
                )
            })?;
        }
        std::fs::create_dir_all(&self.task_temp_root).with_context(|| {
            format!(
                "cannot create task directory: {}",
                self.task_temp_root.display()
            )
        })?;
        probe_writable(&self.task_temp_root)
    }

    /// ダウンロード後に中間ファイル領域を片付ける。
    pub fn clear_task_temp(&self) {
        let _ = std::fs::remove_dir_all(&self.task_temp_root);
    }
}
