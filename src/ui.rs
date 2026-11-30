use std::cell::{Cell, RefCell};
use std::io::{stdout, Write};
use std::time::Duration;
use time::OffsetDateTime;

use anyhow::Result;
use tokio::sync::watch;

use crate::core::output::LineSink;
use crate::core::progress::{
    DownloadIssueLevel, EventSink, ProgressEvent, ProgressState, Stage, StageStatus,
};
use crate::core::result::ResultKey;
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
            let _ = writeln!(self.err.borrow_mut(), "  LOG  | {:<14} : {clean}", "output");
        } else {
            let _ = writeln!(self.out.borrow_mut(), "  LOG  | {:<14} : {clean}", "output");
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
    let started = now_string();
    writeln!(writer, "{}", "=".repeat(ASCII_WIDTH))?;
    writeln!(
        writer,
        "  TAKUMI VID DL  {}   |   mode: cli   |   started: {}",
        render::VERSION,
        started
    )?;
    writeln!(writer, "{}", "=".repeat(ASCII_WIDTH))?;
    writeln!(writer)?;
    writeln!(writer, "{}", section_header("PREFLIGHT"))?;

    let mut printed = vec![false; Stage::ALL.len()];
    let mut runtime_printed = false;
    let mut command_printed = false;
    let mut finished_at: Option<String> = None;

    loop {
        {
            let state = rx.borrow_and_update();
            for (index, (stage, status)) in state.stages.iter().enumerate() {
                if printed[index] {
                    continue;
                }
                let (label, desc) = stage_preflight(*stage);
                match status {
                    StageStatus::Success => {
                        writeln!(writer, "{}", preflight_row(label, desc, "OK"))?;
                        printed[index] = true;
                    }
                    StageStatus::Failed(reason) => {
                        writeln!(writer, "{}", preflight_row(label, desc, "ERROR"))?;
                        writeln!(writer, "           reason: {}", reason)?;
                        printed[index] = true;
                    }
                    _ => {}
                }
            }
            if state.finished && !runtime_printed {
                finished_at = Some(now_string());
                writeln!(writer, "")?;
                writeln!(writer, "{}", section_header("RUNTIME"))?;
                if let Some(result) = &state.result {
                    for row in &result.rows {
                        let label = match row.key {
                            ResultKey::RuntimeDirectory => "runtime dir",
                            ResultKey::YtdlpDirectory => "yt-dlp dir",
                            _ => row.key.cli_label(),
                        };
                        writeln!(writer, "  ENV  | {:<14} : {}", label, row.display_value())?;
                    }
                }
                if let Some(error) = &state.error {
                    writeln!(writer, "  RES  | status        : FAILED")?;
                    writeln!(writer, "           reason: {}", error)?;
                }
                runtime_printed = true;
            }
            if !command_printed {
                if let Some(download) = &state.download {
                    writeln!(writer, "")?;
                    writeln!(writer, "{}", section_header("COMMAND"))?;
                    if let Some(first) = download.command_lines.first() {
                        writeln!(writer, "  CMD  | {:<14} : {}", "exec", first)?;
                    }
                    for line in download.command_lines.iter().skip(1) {
                        writeln!(writer, "         {}", line)?;
                    }
                    writeln!(writer, "")?;
                    writeln!(writer, "{}", section_header("LOG"))?;
                    command_printed = true;
                }
            }
        }
        writer.flush()?;
        if rx.changed().await.is_err() {
            let final_state = rx.borrow();
            if !runtime_printed {
                if let Some(result) = &final_state.result {
                    writeln!(writer, "")?;
                    writeln!(writer, "{}", section_header("RUNTIME"))?;
                    for row in &result.rows {
                        let label = match row.key {
                            ResultKey::RuntimeDirectory => "runtime dir",
                            ResultKey::YtdlpDirectory => "yt-dlp dir",
                            _ => row.key.cli_label(),
                        };
                        writeln!(writer, "  ENV  | {:<14} : {}", label, row.display_value())?;
                    }
                }
                if finished_at.is_none() {
                    finished_at = Some(now_string());
                }
            }
            writeln!(writer, "")?;
            writeln!(writer, "{}", section_header("RESULT"))?;
            let status = if final_state.failed() { "FAILED" } else { "OK" };
            let finished = finished_at.clone().unwrap_or_else(now_string);
            if let Some(error) = &final_state.error {
                writeln!(
                    writer,
                    "  RES  | status        : {}     finished: {}",
                    status, finished
                )?;
                writeln!(writer, "           reason: {}", error)?;
            } else {
                writeln!(
                    writer,
                    "  RES  | status        : {}     finished: {}",
                    status, finished
                )?;
            }
            if let Some(label) = final_state
                .download
                .as_ref()
                .and_then(|download| download.result.clone())
            {
                writeln!(writer, "  RES  | download      : {}", label)?;
            }
            writeln!(writer, "{}", "=".repeat(ASCII_WIDTH))?;
            break;
        }
    }
    Ok(())
}

pub const ASCII_WIDTH: usize = 80;

fn now_string() -> String {
    let format = time::format_description::parse_borrowed::<2>(
        "[year]-[month]-[day] [hour]:[minute]:[second]",
    )
    .unwrap();
    OffsetDateTime::now_local()
        .ok()
        .and_then(|dt| dt.format(&format).ok())
        .unwrap_or_else(|| "unknown".to_string())
}

fn section_header(name: &str) -> String {
    let prefix = format!("--- [ {} ] ", name);
    let rest = ASCII_WIDTH.saturating_sub(prefix.len());
    format!("{}{}", prefix, "-".repeat(rest))
}

fn preflight_row(label: &str, desc: &str, status: &str) -> String {
    let marker = format!("[ {} ]", status);
    let prefix = format!("  CHK  | {:<14} : {}", label, desc);
    let marker_width = 9usize;
    let dots = ASCII_WIDTH.saturating_sub(prefix.len() + 1 + 1 + marker_width);
    format!(
        "{} {} {:>width$}",
        prefix,
        ".".repeat(dots),
        marker,
        width = marker_width
    )
}

fn stage_preflight(stage: Stage) -> (&'static str, &'static str) {
    match stage {
        Stage::OsDetection => ("os", "detecting host platform"),
        Stage::RuntimeDownload => ("runtime dl", "downloading runtime archive"),
        Stage::RuntimeChecksum => ("checksum", "verifying runtime checksum"),
        Stage::RuntimeExtract => ("extract", "extracting runtime archive"),
        Stage::RuntimeInstall => ("install", "installing runtime files"),
        Stage::YtdlpDownload => ("yt-dlp dl", "downloading yt-dlp"),
        Stage::YtdlpInstall => ("yt-dlp install", "installing yt-dlp"),
        Stage::VersionCheck => ("version", "checking tool & runtime versions"),
    }
}

#[cfg(test)]
mod tests;
