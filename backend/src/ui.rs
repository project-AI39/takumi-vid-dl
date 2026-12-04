use std::io::Write;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use time::OffsetDateTime;

pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const ASCII_WIDTH: usize = 80;

use anyhow::Result;
use tokio::sync::watch;

use crate::core::output::LineSink;
use crate::core::progress::{ProgressState, Stage, StageStatus};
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

pub fn result_label(stderr_lines: usize, exit_code: Option<i32>) -> String {
    match exit_code {
        Some(code) if code != 0 => format!("ERROR (exit code {code})"),
        Some(_) if stderr_lines > 0 => format!("WARN (stderr {stderr_lines} lines)"),
        Some(_) => "OK".to_string(),
        None => "ERROR (no exit code)".to_string(),
    }
}

/// すべての端末出力を所有する境界。
///
/// `render()` で状態を ASCII 追記行へ変換し、`LineSink` として yt-dlp の行も
/// 同じ writer へ出力する。端末ハンドルはこの型だけが持つ。
pub struct Output<W: Write + Send, E: Write + Send> {
    out: Mutex<W>,
    err: Mutex<E>,
    stderr_lines: AtomicUsize,
}

impl<W: Write + Send, E: Write + Send> Output<W, E> {
    pub fn new(out: W, err: E) -> Self {
        Self {
            out: Mutex::new(out),
            err: Mutex::new(err),
            stderr_lines: AtomicUsize::new(0),
        }
    }

    pub fn stderr_lines(&self) -> usize {
        self.stderr_lines.load(Ordering::Relaxed)
    }

    fn write_out(&self, text: &str) -> Result<()> {
        writeln!(self.out.lock().unwrap(), "{text}")?;
        Ok(())
    }

    fn flush(&self) -> Result<()> {
        self.out.lock().unwrap().flush()?;
        self.err.lock().unwrap().flush()?;
        Ok(())
    }

    /// 共有状態から ASCII ダッシュボードを出力する。writer を差し替えてテストできる。
    pub async fn render(&self, rx: &mut watch::Receiver<ProgressState>) -> Result<()> {
        for line in banner_lines() {
            self.write_out(&line)?;
        }
        self.write_out("")?;
        self.write_out(&section_header("PREFLIGHT"))?;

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
                    let (label, desc) = (stage.label(), stage.description());
                    match status {
                        StageStatus::Success => {
                            self.write_out(&preflight_row(label, desc, "OK"))?;
                            printed[index] = true;
                        }
                        StageStatus::Skipped => {
                            self.write_out(&preflight_row(label, desc, "SKIP"))?;
                            printed[index] = true;
                        }
                        StageStatus::Aborted => {
                            self.write_out(&preflight_row(label, desc, "ABORT"))?;
                            printed[index] = true;
                        }
                        StageStatus::Failed(reason) => {
                            self.write_out(&preflight_row(label, desc, "ERROR"))?;
                            self.write_out(&format!("           reason: {}", reason))?;
                            printed[index] = true;
                        }
                        _ => {}
                    }
                }
                if state.finished && !runtime_printed {
                    finished_at = Some(now_string());
                    self.write_out("")?;
                    self.write_runtime(&state)?;
                    if let Some(error) = &state.error {
                        self.write_out("  RES  | status        : FAILED")?;
                        self.write_out(&format!("           reason: {}", error))?;
                    }
                    runtime_printed = true;
                }
                if !command_printed && let Some(download) = &state.download {
                    self.write_out("")?;
                    self.write_out(&section_header("COMMAND"))?;
                    self.write_out(&format!("  CMD  | {:<14} : {}", "exec", download.command))?;
                    self.write_out("")?;
                    self.write_out(&section_header("LOG"))?;
                    command_printed = true;
                }
            }
            self.flush()?;
            if rx.changed().await.is_err() {
                let final_state = rx.borrow();
                if !runtime_printed {
                    self.write_out("")?;
                    self.write_runtime(&final_state)?;
                    if finished_at.is_none() {
                        finished_at = Some(now_string());
                    }
                }
                let finished = finished_at.clone().unwrap_or_else(now_string);
                for line in result_section_lines(&final_state, &finished) {
                    self.write_out(&line)?;
                }
                break;
            }
        }
        Ok(())
    }

    fn write_runtime(&self, state: &ProgressState) -> Result<()> {
        for line in runtime_section_lines(state) {
            self.write_out(&line)?;
        }
        Ok(())
    }

    /// 固定時刻で完全なダッシュボードを 1 回描画する。ゴールデンテストと `render` の最終出力の基準。
    /// 行組み立ては `render_state` に一本化し、ここでは書出しだけを行う。
    pub fn write_dashboard(
        &self,
        state: &ProgressState,
        started_at: &str,
        finished_at: &str,
    ) -> Result<()> {
        for line in render_state(state, started_at, finished_at) {
            self.write_out(&line)?;
        }
        Ok(())
    }
}

impl<W, E> LineSink for Output<W, E>
where
    W: Write + Send,
    E: Write + Send,
{
    fn line(&self, text: &str, stderr: bool) {
        let clean = strip_ansi(text);
        if stderr {
            self.stderr_lines.fetch_add(1, Ordering::Relaxed);
            let _ = writeln!(
                self.err.lock().unwrap(),
                "  LOG  | {:<14} : {clean}",
                "output"
            );
        } else {
            let _ = writeln!(
                self.out.lock().unwrap(),
                "  LOG  | {:<14} : {clean}",
                "output"
            );
        }
    }
}

fn banner_lines() -> Vec<String> {
    banner_lines_at(&now_string())
}

/// 追記行の単一組み立て。`render` の最終出力と `write_dashboard` が共用する。
/// 順序: banner → "" → PREFLIGHT → preflight → (RUNTIME) → (COMMAND/LOG) → "" → RESULT → footer。
pub fn render_state(state: &ProgressState, started_at: &str, finished_at: &str) -> Vec<String> {
    let mut lines = Vec::new();
    lines.extend(banner_lines_at(started_at));
    lines.push(String::new());
    lines.push(section_header("PREFLIGHT"));
    lines.extend(preflight_lines(state));

    if state.result.is_some() || state.finished {
        lines.push(String::new());
        lines.extend(runtime_section_lines(state));
        if let Some(error) = &state.error {
            lines.push("  RES  | status        : FAILED".to_string());
            lines.push(format!("           reason: {}", error));
        }
    }

    lines.extend(download_section_lines(state));

    lines.extend(result_section_lines(state, finished_at));
    lines
}

fn preflight_lines(state: &ProgressState) -> Vec<String> {
    let mut lines = Vec::new();
    for (stage, status) in &state.stages {
        let (label, desc) = (stage.label(), stage.description());
        match status {
            StageStatus::Success => lines.push(preflight_row(label, desc, "OK")),
            StageStatus::Skipped => lines.push(preflight_row(label, desc, "SKIP")),
            StageStatus::Aborted => lines.push(preflight_row(label, desc, "ABORT")),
            StageStatus::Failed(reason) => {
                lines.push(preflight_row(label, desc, "ERROR"));
                lines.push(format!("           reason: {}", reason));
            }
            _ => {}
        }
    }
    lines
}

fn runtime_section_lines(state: &ProgressState) -> Vec<String> {
    let mut lines = vec![section_header("RUNTIME")];
    if let Some(result) = &state.result {
        for row in &result.rows {
            lines.push(format!(
                "  ENV  | {:<14} : {}",
                row.key.label(),
                row.display_value()
            ));
        }
    }
    lines
}

fn download_section_lines(state: &ProgressState) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(download) = &state.download {
        lines.push(String::new());
        lines.push(section_header("COMMAND"));
        lines.push(format!("  CMD  | {:<14} : {}", "exec", download.command));
        lines.push(String::new());
        lines.push(section_header("LOG"));
    }
    lines
}

/// 最終 status の単一判定。`render` と `write_dashboard` が共用する。
pub fn result_status(state: &ProgressState) -> String {
    if state.error.is_some() {
        "FAILED".to_string()
    } else if let Some(label) = state
        .download
        .as_ref()
        .and_then(|download| download.result.clone())
    {
        label
    } else {
        "OK".to_string()
    }
}

fn result_section_lines(state: &ProgressState, finished_at: &str) -> Vec<String> {
    let mut lines = vec![
        String::new(),
        section_header("RESULT"),
        format!(
            "  RES  | {:<14} : {:<6} finished: {}",
            "status",
            result_status(state),
            finished_at
        ),
    ];
    if let Some(error) = &state.error {
        lines.push(format!("           reason: {}", error));
    }
    lines.push("=".repeat(ASCII_WIDTH));
    lines
}

fn banner_lines_at(started_at: &str) -> Vec<String> {
    vec![
        "=".repeat(ASCII_WIDTH),
        format!(
            "  TAKUMI VID DL  {}   |   mode: cli   |   started: {}",
            VERSION, started_at
        ),
        "=".repeat(ASCII_WIDTH),
    ]
}

fn now_string() -> String {
    static FORMAT: OnceLock<Vec<time::format_description::BorrowedFormatItem<'static>>> =
        OnceLock::new();
    let format = FORMAT.get_or_init(|| {
        time::format_description::parse_borrowed::<2>(
            "[year]-[month]-[day] [hour]:[minute]:[second]",
        )
        .unwrap()
    });
    OffsetDateTime::now_local()
        .ok()
        .and_then(|dt| dt.format(format.as_slice()).ok())
        .unwrap_or_else(|| "unknown".to_string())
}

fn section_header(name: &str) -> String {
    let prefix = format!("--- [ {} ] ", name);
    let rest = ASCII_WIDTH.saturating_sub(prefix.len());
    format!("{}{}", prefix, "-".repeat(rest))
}

fn preflight_row(label: &str, desc: &str, status: &str) -> String {
    format!("  CHK  | {:<14} : {:<40} [ {} ]", label, desc, status)
}

#[cfg(test)]
mod tests;
