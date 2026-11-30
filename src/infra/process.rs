use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Stdio;

use anyhow::{Context, Result};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;

use crate::core::layout::{Platform, RuntimePaths};
use crate::core::output::LineSink;
use crate::core::versions::{process_output, tool_paths, Tool, VersionLine};

async fn run_version(tool: Tool, path: &Path) -> Result<String> {
    let output = Command::new(path)
        .args(tool.args())
        .output()
        .await
        .with_context(|| format!("cannot start {}", path.display()))?;
    process_output(tool, output)
}

pub async fn check_all(runtime: &RuntimePaths, platform: Platform) -> Result<Vec<VersionLine>> {
    let mut results = Vec::new();
    for (tool, path) in tool_paths(runtime, platform) {
        let text = run_version(tool, &path).await?;
        results.push(VersionLine { tool, text });
    }
    Ok(results)
}

/// 配置済み ffmpeg / ffprobe のディレクトリを PATH の先頭に置く。
pub fn yt_dlp_path_env_from(runtime: &RuntimePaths, existing: Option<&OsStr>) -> Result<OsString> {
    let mut dirs = vec![runtime.ffmpeg_dir.clone()];
    if let Some(value) = existing {
        dirs.extend(std::env::split_paths(value));
    }
    std::env::join_paths(dirs).context("cannot build PATH for yt-dlp")
}

pub fn yt_dlp_path_env(runtime: &RuntimePaths) -> Result<OsString> {
    let existing = std::env::var_os("PATH");
    yt_dlp_path_env_from(runtime, existing.as_deref())
}

/// `\n` と `\r` の両方を行区切りとして扱い、完全な行だけを返す。
/// 末尾の途中行は `pending` に残す。
pub fn split_lines(text: &str, pending: &mut String) -> Vec<String> {
    let mut lines = Vec::new();
    for ch in text.chars() {
        match ch {
            '\n' | '\r' => {
                if !pending.is_empty() {
                    lines.push(std::mem::take(pending));
                }
            }
            _ => pending.push(ch),
        }
    }
    lines
}

/// 読み取ったチャンクを行へ分割し、sink へ渡す。端末への書き込みは行わない。
///
/// マルチバイト UTF-8 文字がチャンク境界で分断されても壊れないよう、
/// 未処理のバイトを保持してから行区切りを探し、完全な行だけをデコードする。
pub async fn emit_lines<R: AsyncRead + Unpin>(
    mut reader: R,
    sink: &dyn LineSink,
    stderr: bool,
) -> Result<()> {
    let mut buffer = [0u8; 8192];
    let mut pending: Vec<u8> = Vec::new();
    loop {
        let count = reader
            .read(&mut buffer)
            .await
            .context("cannot read yt-dlp output")?;
        if count == 0 {
            break;
        }
        pending.extend_from_slice(&buffer[..count]);
        let mut start = 0usize;
        let mut i = 0usize;
        while i < pending.len() {
            if pending[i] == b'\n' || pending[i] == b'\r' {
                if i > start {
                    let line = String::from_utf8_lossy(&pending[start..i]).to_string();
                    sink.line(&line, stderr);
                }
                start = i + 1;
            }
            i += 1;
        }
        if start > 0 {
            pending.drain(..start);
        }
    }
    if !pending.is_empty() {
        let line = String::from_utf8_lossy(&pending).to_string();
        sink.line(&line, stderr);
    }
    Ok(())
}

/// 配置済み yt-dlp をシェルなしで起動し、出力を sink へ行として流す。
pub async fn run_ytdlp(
    path: &Path,
    argv: &[OsString],
    path_env: &OsStr,
    sink: &dyn LineSink,
) -> Result<std::process::ExitStatus> {
    let mut child = Command::new(path)
        .args(argv)
        .env("PATH", path_env)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("cannot start {}", path.display()))?;
    let stdout = child.stdout.take().expect("stdout must be piped");
    let stderr = child.stderr.take().expect("stderr must be piped");
    let (out, err) = tokio::join!(
        emit_lines(stdout, sink, false),
        emit_lines(stderr, sink, true)
    );
    out?;
    err?;
    child.wait().await.context("cannot wait for yt-dlp")
}
