use std::cell::{Cell, RefCell};
use std::io::{stdout, Write};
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
        Some(code) if code != 0 => format!("ERROR (exit code {code})"),
        Some(_) if stderr_lines > 0 => format!("WARN (stderr {stderr_lines} lines)"),
        Some(_) => "OK".to_string(),
        None => "ERROR (no exit code)".to_string(),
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

#[allow(dead_code)]
pub struct PanelWriter<W: Write> {
    writer: W,
    rendered: bool,
    last_height: usize,
    last_lines: Vec<String>,
}

#[allow(dead_code)]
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

/// 引数あり起動の表示。TTY の有無にかかわらず ASCII の追記行だけを出力する。
pub async fn run(mut rx: watch::Receiver<ProgressState>) -> Result<()> {
    let mut out = stdout();
    run_ascii_lines(&mut rx, &mut out).await
}

/// 旧パネル側の描画ループ。描画ルート停止後も復元用に残置する。
#[allow(dead_code)]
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

/// ASCII の追記行だけを出力する描画ループ。writer を差し替えてテストできる。
async fn run_ascii_lines<W: Write>(
    rx: &mut watch::Receiver<ProgressState>,
    writer: &mut W,
) -> Result<()> {
    for line in ascii_banner_lines() {
        writeln!(writer, "{line}")?;
    }
    writeln!(writer, "{}", ascii_divider("bootstrap"))?;
    let mut printed = vec![false; Stage::ALL.len()];
    let mut result_printed = false;
    let mut command_printed = false;

    loop {
        {
            let state = rx.borrow_and_update();
            for (index, (stage, status)) in state.stages.iter().enumerate() {
                if printed[index] {
                    continue;
                }
                match status {
                    StageStatus::Success => {
                        writeln!(writer, "{:<9} {}", "[ OK ]", stage.label())?;
                        printed[index] = true;
                    }
                    StageStatus::Failed(reason) => {
                        writeln!(writer, "{:<9} {}: {}", "[ ERROR ]", stage.label(), reason)?;
                        printed[index] = true;
                    }
                    _ => {}
                }
            }
            if state.finished && !result_printed {
                writeln!(writer, "{}", ascii_divider("runtime"))?;
                if let Some(result) = &state.result {
                    for row in &result.rows {
                        writeln!(
                            writer,
                            "{}",
                            ascii_field(row.key.cli_label(), row.display_value())
                        )?;
                    }
                }
                if let Some(error) = &state.error {
                    writeln!(writer, "{:<9} {}", "[ ERROR ]", error)?;
                } else {
                    writeln!(writer, "{}", ascii_divider("status"))?;
                    writeln!(writer, "{}", ascii_summary(&state))?;
                }
                result_printed = true;
            }
            if !command_printed {
                if let Some(download) = &state.download {
                    writeln!(writer, "{}", ascii_divider("yt-dlp"))?;
                    for line in &download.command_lines {
                        writeln!(writer, "{line}")?;
                    }
                    command_printed = true;
                }
            }
        }
        writer.flush()?;
        if rx.changed().await.is_err() {
            let label = rx
                .borrow()
                .download
                .as_ref()
                .and_then(|download| download.result.clone());
            if let Some(label) = label {
                writeln!(writer, "Download status: {label}")?;
                writer.flush()?;
            }
            break;
        }
    }
    Ok(())
}

pub const ASCII_WIDTH: usize = 80;
const METER_WIDTH: usize = 24;

fn ascii_banner_lines() -> Vec<String> {
    let title = format!("TAKUMI VID DL {}", render::VERSION);
    let inner = ASCII_WIDTH - 2;
    vec![
        format!("+{}+", "-".repeat(inner)),
        format!("| {:<width$} |", title, width = inner - 2),
        format!("+{}+", "-".repeat(inner)),
    ]
}

fn ascii_divider(label: &str) -> String {
    let rest = ASCII_WIDTH.saturating_sub(label.chars().count() + 4);
    format!("-- {label} {}", "-".repeat(rest))
}

fn ascii_field(label: &str, value: &str) -> String {
    let width = 24usize;
    let dots = width.saturating_sub(label.chars().count());
    format!("{label} {} {value}", ".".repeat(dots))
}

fn ascii_summary(state: &ProgressState) -> String {
    let label = if state.failed() { "FAILED" } else { "READY" };
    let resolved = state.resolved();
    let skipped = state.skipped();
    let secs = state
        .result
        .as_ref()
        .map(|result| result.elapsed.as_secs_f64())
        .unwrap_or(0.0);
    let total = Stage::ALL.len().max(1);
    let fill = (resolved * METER_WIDTH) / total;
    let meter = format!("[{}{}]", "#".repeat(fill), ".".repeat(METER_WIDTH - fill));
    let mut line = format!("{label}  {meter}  {resolved}/{total} stages");
    if skipped > 0 {
        line.push_str(&format!("  {skipped} skipped"));
    }
    line.push_str(&format!("  elapsed {secs:.1}s"));
    line
}

#[cfg(test)]
mod tests;
