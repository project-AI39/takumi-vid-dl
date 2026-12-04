use std::path::Path;

use anyhow::{Context, Result};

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
