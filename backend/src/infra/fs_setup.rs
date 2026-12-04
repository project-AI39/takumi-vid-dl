use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::core::layout::Platform;
use crate::infra::paths::{Workspace, resolve_paths};

fn probe_writable(dir: &Path) -> Result<()> {
    let probe = dir.join(format!(".write-probe-{}", std::process::id()));
    std::fs::write(&probe, b"")
        .with_context(|| format!("directory is not writable: {}", dir.display()))?;
    std::fs::remove_file(&probe)
        .with_context(|| format!("probe file cannot be removed: {}", dir.display()))?;
    Ok(())
}

/// 終了済みプロセスが残した `run-*` / `task-*` だけを片付ける。
/// 名前は現行の `<pid>` と旧形式の `<pid>-<nanos>` の両方に対応する.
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

/// 実行ファイル位置から副作用ありで解決する。bootstrap・実行系から使う。
pub fn discover_from_exe() -> Result<Workspace> {
    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow::anyhow!("executable has no parent directory"))?;
    let detected = crate::core::layout::detect()?;
    discover(root, detected)
}

/// 一時ディレクトリを実際に使う直前に作成する。
pub fn ensure_run_temp(workspace: &Workspace) -> Result<()> {
    std::fs::create_dir_all(&workspace.run_temp_root).with_context(|| {
        format!(
            "cannot create run directory: {}",
            workspace.run_temp_root.display()
        )
    })?;
    probe_writable(&workspace.run_temp_root)
}

/// ダウンロード直前に中間ファイル領域を空の状態で用意する。
pub fn prepare_task_temp(workspace: &Workspace) -> Result<()> {
    if workspace.task_temp_root.exists() {
        std::fs::remove_dir_all(&workspace.task_temp_root).with_context(|| {
            format!(
                "cannot clear task directory: {}",
                workspace.task_temp_root.display()
            )
        })?;
    }
    std::fs::create_dir_all(&workspace.task_temp_root).with_context(|| {
        format!(
            "cannot create task directory: {}",
            workspace.task_temp_root.display()
        )
    })?;
    probe_writable(&workspace.task_temp_root)
}

/// ダウンロード後に中間ファイル領域を片付ける。
pub fn clear_task_temp(workspace: &Workspace) {
    let _ = std::fs::remove_dir_all(&workspace.task_temp_root);
}
