use std::cell::{Cell, RefCell};
use std::io::{stdout, IsTerminal, Write};
use std::time::Duration;

use anyhow::Result;
use tokio::sync::watch;

use crate::core::output::LineSink;
use crate::core::progress::{
    DownloadIssueLevel, EventSink, ProgressEvent, ProgressState, Stage, StageStatus,
};
pub mod render;
pub mod tui;
pub use render::*;

/// yt-dlp 由来の ANSI エスケープと bare CR を best-effort で落とす。
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    let mut escaped = false;
                    for next in chars.by_ref() {
                        if next == '\u{7}' {
                            break;
                        }
                        if next == '\u{1b}' {
                            escaped = true;
                            continue;
                        }
                        if escaped && next == '\\' {
                            break;
                        }
                        escaped = false;
                    }
                }
                Some(_) => {}
                None => break,
            },
            '\r' => {}
            _ => out.push(ch),
        }
    }
    out
}

/// 情報が失われないように単語境界を優先して折り返す。
pub fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut result = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            let push_chunks = |word: &str, line: &mut String, result: &mut Vec<String>| {
                let mut rest = word;
                while rest.chars().count() > width {
                    let cut = rest
                        .char_indices()
                        .nth(width)
                        .map(|(index, _)| index)
                        .unwrap_or(rest.len());
                    result.push(rest[..cut].to_string());
                    rest = &rest[cut..];
                }
                line.push_str(rest);
            };
            if line.is_empty() {
                push_chunks(word, &mut line, &mut result);
            } else if line.chars().count() + 1 + word.chars().count() <= width {
                line.push(' ');
                line.push_str(word);
            } else {
                result.push(std::mem::take(&mut line));
                push_chunks(word, &mut line, &mut result);
            }
        }
        result.push(line);
    }
    result
}

pub fn result_label(stderr_lines: usize, exit_code: Option<i32>) -> String {
    match exit_code {
        Some(code) if code != 0 => format!("エラー（exit code {code}）"),
        Some(_) if stderr_lines > 0 => format!("問題あり（stderr {stderr_lines}行）"),
        Some(_) => "正常".to_string(),
        None => "エラー（exit code なし）".to_string(),
    }
}

/// TTY 用: yt-dlp の行を状態へ push し、UI task に再描画させる。
pub struct StateLineSink {
    tx: watch::Sender<ProgressState>,
    stderr_lines: Cell<usize>,
}

impl StateLineSink {
    pub fn new(tx: watch::Sender<ProgressState>) -> Self {
        Self {
            tx,
            stderr_lines: Cell::new(0),
        }
    }

    pub fn stderr_lines(&self) -> usize {
        self.stderr_lines.get()
    }
}

impl LineSink for StateLineSink {
    fn line(&self, text: &str, stderr: bool) {
        let clean = strip_ansi(text);
        if stderr {
            self.stderr_lines.set(self.stderr_lines.get() + 1);
        }
        let level = if clean.starts_with("ERROR:") {
            DownloadIssueLevel::Error
        } else {
            DownloadIssueLevel::Warning
        };
        for (index, row) in wrap_text(&clean, crate::ui::render::CONTENT_WIDTH)
            .into_iter()
            .enumerate()
        {
            self.tx.emit(ProgressEvent::DownloadLine {
                text: row.clone(),
                stderr: stderr && index == 0,
            });
            if stderr {
                self.tx
                    .emit(ProgressEvent::DownloadIssue { text: row, level });
            }
        }
    }
}

/// 非 TTY 用: yt-dlp の行を全て通常行として直接出力する。
pub struct PlainLineSink<W: Write, E: Write> {
    out: RefCell<W>,
    err: RefCell<E>,
    stderr_lines: Cell<usize>,
}

impl<W: Write, E: Write> PlainLineSink<W, E> {
    pub fn new(out: W, err: E) -> Self {
        Self {
            out: RefCell::new(out),
            err: RefCell::new(err),
            stderr_lines: Cell::new(0),
        }
    }

    pub fn stderr_lines(&self) -> usize {
        self.stderr_lines.get()
    }
}

impl<W: Write, E: Write> LineSink for PlainLineSink<W, E> {
    fn line(&self, text: &str, stderr: bool) {
        let clean = strip_ansi(text);
        if stderr {
            self.stderr_lines.set(self.stderr_lines.get() + 1);
            let _ = writeln!(self.err.borrow_mut(), "{clean}");
        } else {
            let _ = writeln!(self.out.borrow_mut(), "{clean}");
        }
    }
}

pub struct PanelWriter<W: Write> {
    writer: W,
    rendered: bool,
    last_height: usize,
    last_lines: Vec<String>,
}

impl<W: Write> PanelWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            rendered: false,
            last_height: 0,
            last_lines: Vec::new(),
        }
    }

    /// パネルを描画する。2回目以降は直前のパネル高さだけカーソルを戻し、
    /// パネル内の行だけを上書きする。内容が同じなら再描画しない。
    pub fn draw(&mut self, lines: &[String]) -> Result<()> {
        if self.rendered && self.last_lines.as_slice() == lines {
            return Ok(());
        }
        if self.rendered {
            write!(self.writer, "\x1b[{}A", self.last_height)?;
        }
        for line in lines {
            write!(self.writer, "\r{line}\r\n")?;
        }
        self.last_height = lines.len();
        self.last_lines = lines.to_vec();
        self.rendered = true;
        self.writer.flush()?;
        Ok(())
    }
}

pub async fn run(mut rx: watch::Receiver<ProgressState>) -> Result<()> {
    if !stdout().is_terminal() {
        return run_plain(&mut rx).await;
    }

    run_panel(
        &mut rx,
        PanelWriter::new(stdout()),
        Duration::from_millis(120),
    )
    .await
}

/// パネル側の描画ループ。writer を差し替えてテストできるように切り出している。
async fn run_panel<W: Write>(
    rx: &mut watch::Receiver<ProgressState>,
    mut writer: PanelWriter<W>,
    tick: Duration,
) -> Result<()> {
    let mut ticker = tokio::time::interval(tick);
    let mut frame = 0;
    {
        let state = rx.borrow_and_update();
        writer.draw(&render_panel(&state, frame))?;
    }

    loop {
        let closed = tokio::select! {
            changed = rx.changed() => changed.is_err(),
            _ = ticker.tick() => { frame += 1; false }
        };
        {
            let state = rx.borrow_and_update();
            writer.draw(&render_panel(&state, frame))?;
        }
        if closed {
            break;
        }
    }
    Ok(())
}

async fn run_plain(rx: &mut watch::Receiver<ProgressState>) -> Result<()> {
    let mut printed = vec![false; Stage::ALL.len()];
    let mut download_command_printed = false;
    loop {
        let snapshot = {
            let state = rx.borrow_and_update();
            for (index, (stage, status)) in state.stages.iter().enumerate() {
                if printed[index] {
                    continue;
                }
                match status {
                    StageStatus::Success => {
                        println!("ok - {}", stage.label());
                        printed[index] = true;
                    }
                    StageStatus::Failed(reason) => {
                        println!("error - {}: {}", stage.label(), reason);
                        printed[index] = true;
                    }
                    _ => {}
                }
            }
            if !download_command_printed {
                if let Some(download) = &state.download {
                    for line in &download.command_lines {
                        println!("{line}");
                    }
                    download_command_printed = true;
                }
            }
            (
                state.error.clone(),
                state.result.clone(),
                state
                    .download
                    .as_ref()
                    .and_then(|download| download.result.clone()),
            )
        };

        if rx.changed().await.is_err() {
            if let Some(error) = snapshot.0 {
                println!("error: {error}");
            } else if let Some(result) = snapshot.1 {
                for row in result.rows {
                    println!("{}", row.cli_line());
                }
            }
            if let Some(label) = snapshot.2 {
                println!("{label}");
            }
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
