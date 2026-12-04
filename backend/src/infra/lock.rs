use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};

/// bootstrap 同時実行の排他用ロック。`app_root/bootstrap.lock` を使 inn。
/// クラッシュ時の残骸は10分で陳腐化とみなし、取得時に除去する。
pub struct BootstrapLock {
    path: PathBuf,
}

impl BootstrapLock {
    pub fn path(app_root: &Path) -> PathBuf {
        app_root.join("bootstrap.lock")
    }

    pub async fn acquire(app_root: &Path) -> Result<Self> {
        let path = Self::path(app_root);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    use std::io::Write;
                    let _ = writeln!(
                        file,
                        "pid={} time={}",
                        std::process::id(),
                        time::OffsetDateTime::now_utc()
                            .format(&time::format_description::well_known::Rfc3339)
                            .unwrap_or_default()
                    );
                    return Ok(Self { path });
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    if is_stale(&path) {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    if tokio::time::Instant::now() >= deadline {
                        anyhow::bail!(
                            "bootstrap is running in another process: {}",
                            path.display()
                        );
                    }
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                Err(error) => {
                    return Err(error)
                        .with_context(|| format!("cannot create lock: {}", path.display()));
                }
            }
        }
    }
}

impl Drop for BootstrapLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn is_stale(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return true;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    modified
        .elapsed()
        .is_ok_and(|age| age > Duration::from_secs(600))
}
