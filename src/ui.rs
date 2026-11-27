use std::io::{stdout, IsTerminal, Write};
use std::time::Duration;

use anyhow::Result;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget};
use tokio::sync::watch;

use crate::progress::{ProgressState, Stage, StageStatus};

const PANEL_WIDTH: u16 = 96;
const PANEL_BG: Color = Color::Rgb(16, 18, 28);
const BRIGHT_MAGENTA: Color = Color::Rgb(255, 140, 220);
const LABEL_WIDTH: usize = 16;
const CONTENT_WIDTH: usize = (PANEL_WIDTH as usize) - 4;
const VALUE_WIDTH: usize = CONTENT_WIDTH - LABEL_WIDTH - 2;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const VERSION: &str = "v0.1.0";
const TAGLINE: &str = "portable runtime bootstrap";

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

fn ansi_color(style: Style) -> Option<String> {
    let code = match style.fg {
        Some(Color::Rgb(r, g, b)) => return Some(format!("\x1b[38;2;{r};{g};{b}m")),
        Some(Color::LightYellow) => "\x1b[93m",
        Some(Color::LightMagenta) => "\x1b[95m",
        Some(Color::Green) => "\x1b[92m",
        Some(Color::Yellow) => "\x1b[93m",
        Some(Color::Red) => "\x1b[91m",
        Some(Color::Gray) => "\x1b[37m",
        Some(Color::DarkGray) => "\x1b[90m",
        Some(Color::Black) => "\x1b[30m",
        Some(Color::White) => "\x1b[97m",
        _ => return None,
    };
    Some(code.to_string())
}

fn ansi_background(style: Style) -> Option<String> {
    match style.bg {
        Some(Color::Rgb(r, g, b)) => Some(format!("\x1b[48;2;{r};{g};{b}m")),
        Some(Color::Green) => Some("\x1b[42m".to_string()),
        Some(Color::Yellow) => Some("\x1b[43m".to_string()),
        Some(Color::Red) => Some("\x1b[41m".to_string()),
        Some(Color::Gray) | Some(Color::DarkGray) => Some("\x1b[100m".to_string()),
        Some(Color::Black) => Some("\x1b[40m".to_string()),
        _ => None,
    }
}

fn styled_run(text: &str, style: Style) -> String {
    let mut output = String::new();
    let mut styled = false;
    if style.add_modifier.contains(Modifier::BOLD) {
        output.push_str("\x1b[1m");
        styled = true;
    }
    if let Some(color) = ansi_color(style) {
        output.push_str(&color);
        styled = true;
    }
    if let Some(color) = ansi_background(style) {
        output.push_str(&color);
        styled = true;
    }
    output.push_str(text);
    if styled {
        output.push_str("\x1b[0m");
    }
    output
}

fn buffer_lines(buffer: &Buffer, area: Rect) -> Vec<String> {
    let mut lines = Vec::with_capacity(area.height as usize);
    for y in area.y..area.bottom() {
        let mut line = String::new();
        let mut run = String::new();
        let mut current_style = Style::default();
        let mut has_run = false;
        for x in area.x..area.right() {
            if let Some(cell) = buffer.cell((x, y)) {
                let style = cell.style();
                if has_run && style != current_style {
                    line.push_str(&styled_run(&run, current_style));
                    run.clear();
                }
                current_style = style;
                run.push_str(cell.symbol());
                has_run = true;
            }
        }
        if has_run {
            line.push_str(&styled_run(&run, current_style));
        }
        lines.push(line);
    }
    lines
}

fn status_marker(status: &StageStatus, frame: usize) -> (&'static str, Style) {
    match status {
        StageStatus::Pending => ("·", Style::default().fg(Color::Gray)),
        StageStatus::Skipped => ("↷", Style::default().fg(Color::Gray)),
        StageStatus::Aborted => ("–", Style::default().fg(Color::Gray)),
        StageStatus::Running => (
            SPINNER[frame % SPINNER.len()],
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        StageStatus::Success => ("✓", Style::default().fg(Color::Green)),
        StageStatus::Failed(_) => ("✗", Style::default().fg(Color::Red)),
    }
}

fn status_badge(status: &StageStatus) -> (String, Style) {
    let (label, style) = match status {
        StageStatus::Pending => (
            "wait",
            Style::default().fg(Color::White).bg(Color::DarkGray),
        ),
        StageStatus::Skipped => (
            "skip",
            Style::default().fg(Color::White).bg(Color::DarkGray),
        ),
        StageStatus::Aborted => (
            "halt",
            Style::default().fg(Color::White).bg(Color::DarkGray),
        ),
        StageStatus::Running => (
            "running",
            Style::default().fg(Color::Black).bg(Color::Yellow),
        ),
        StageStatus::Success => ("done", Style::default().fg(Color::Black).bg(Color::Green)),
        StageStatus::Failed(_) => ("error", Style::default().fg(Color::White).bg(Color::Red)),
    };
    (format!(" {label} "), style)
}

fn header_style() -> Style {
    Style::default()
        .fg(Color::LightYellow)
        .add_modifier(Modifier::BOLD)
}

fn truncate_end(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_string();
    }
    let keep = max.saturating_sub(1);
    let mut out: String = chars[..keep].iter().collect();
    out.push('…');
    out
}

fn fit_value(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= VALUE_WIDTH {
        return text.to_string();
    }
    let keep = VALUE_WIDTH - 1;
    if text.contains('\\') || text.contains('/') {
        let mut out = String::from("…");
        out.extend(chars[chars.len() - keep..].iter());
        out
    } else {
        let mut out: String = chars[..keep].iter().collect();
        out.push('…');
        out
    }
}

fn pretty_label(label: &str) -> &str {
    match label {
        "platform" => "Platform",
        "runtime directory" => "Runtime",
        "error" => "Error",
        other => other,
    }
}

fn panel_height(results: usize, finished: bool) -> u16 {
    let mut inner = 1 + 1 + Stage::ALL.len();
    if finished {
        inner += 1 + results + 1 + 1;
    }
    (inner + 2) as u16
}

fn apply_background(buffer: &mut Buffer, area: Rect) {
    for y in area.y..area.bottom() {
        for x in area.x..area.right() {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                let style = cell.style();
                if style.bg != Some(Color::Reset) {
                    continue;
                }
                cell.set_style(Style::default().bg(PANEL_BG));
            }
        }
    }
}

fn set_cell(buffer: &mut Buffer, x: u16, y: u16, symbol: &str, style: Style) {
    if let Some(cell) = buffer.cell_mut((x, y)) {
        cell.set_symbol(symbol);
        cell.set_style(style);
    }
}

fn draw_divider(buffer: &mut Buffer, area: Rect, y: u16, label: &str) {
    let border = Style::default().fg(Color::White);
    set_cell(buffer, area.x, y, "╠", border);
    set_cell(buffer, area.right() - 1, y, "╣", border);
    for x in area.x + 1..area.right() - 1 {
        set_cell(buffer, x, y, "═", border);
    }
    for (i, ch) in label.chars().enumerate() {
        let x = area.x + 3 + i as u16;
        if x < area.right() - 1 {
            set_cell(buffer, x, y, &ch.to_string(), header_style());
        }
    }
}

fn render_row(buffer: &mut Buffer, x: u16, y: u16, width: u16, line: Line) {
    Paragraph::new(line).render(Rect::new(x, y, width, 1), buffer);
}

fn banner_line() -> Line<'static> {
    let gap = CONTENT_WIDTH - TAGLINE.chars().count() - VERSION.chars().count();
    Line::from(vec![
        Span::styled(TAGLINE, Style::default().fg(Color::Gray)),
        Span::raw(" ".repeat(gap)),
        Span::styled(VERSION, Style::default().fg(Color::Gray)),
    ])
}

fn stage_line(stage: Stage, status: &StageStatus, frame: usize) -> Line<'static> {
    let (marker, marker_style) = status_marker(status, frame);
    let (badge, badge_style) = status_badge(status);
    let text = match status {
        StageStatus::Failed(reason) => format!("{} - {reason}", stage.label()),
        _ => stage.label().to_string(),
    };
    let marker_text = format!("{marker:<3}");
    let badge_len = badge.chars().count();
    let shown = truncate_end(&text, CONTENT_WIDTH - 4 - badge_len);
    let gap = CONTENT_WIDTH - 1 - marker_text.chars().count() - shown.chars().count() - badge_len;
    Line::from(vec![
        Span::styled("▎", marker_style),
        Span::styled(marker_text, marker_style),
        Span::styled(shown, Style::default().fg(BRIGHT_MAGENTA)),
        Span::raw(" ".repeat(gap)),
        Span::styled(badge, badge_style),
    ])
}

fn result_line(label: &str, value: &str) -> Line<'static> {
    let name = pretty_label(label);
    let display = if name == "FFmpeg" || name == "ffprobe" {
        value
            .find(" Copyright")
            .map_or(value, |index| &value[..index])
    } else {
        value
    };
    let shown = fit_value(display);
    let label_text = format!("{name:<LABEL_WIDTH$}");
    let gap = CONTENT_WIDTH - label_text.chars().count() - 2 - shown.chars().count();
    Line::from(vec![
        Span::styled(label_text, Style::default().fg(Color::Gray)),
        Span::styled("→ ", Style::default().fg(BRIGHT_MAGENTA)),
        Span::styled(shown, Style::default().fg(BRIGHT_MAGENTA)),
        Span::raw(" ".repeat(gap)),
    ])
}

fn summary_line(state: &ProgressState) -> Line<'static> {
    let failed = state.failed();
    let state_style = if failed {
        Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
    } else {
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD)
    };
    let label = if failed { "FAILED" } else { "READY" };
    let resolved = state.resolved();
    let skipped = state.skipped();
    let secs = state
        .result
        .as_ref()
        .map(|result| result.elapsed.as_secs_f64())
        .unwrap_or(0.0);
    let detail = if skipped > 0 {
        format!(
            "{resolved}/{} stages   {skipped} skipped   elapsed {secs:.1}s",
            Stage::ALL.len()
        )
    } else {
        format!(
            "{resolved}/{} stages   elapsed {secs:.1}s",
            Stage::ALL.len()
        )
    };
    let fixed = 2 + label.chars().count() + Stage::ALL.len() + 3 + detail.chars().count();
    let gap = CONTENT_WIDTH.saturating_sub(fixed).max(3);
    let mut spans = vec![
        Span::styled(
            "● ",
            if failed {
                Style::default().fg(Color::Red)
            } else {
                Style::default().fg(Color::Green)
            },
        ),
        Span::styled(label.to_string(), state_style),
        Span::raw(" ".repeat(gap)),
    ];
    for index in 0..Stage::ALL.len() {
        let style = if index < resolved {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::Gray)
        };
        spans.push(Span::styled("▰", style));
    }
    spans.push(Span::raw("   ".to_string()));
    spans.push(Span::styled(detail, Style::default().fg(Color::Gray)));
    Line::from(spans)
}

/// 状態から描画行を組み立てる純粋関数。端末・tokio に依存しない。
pub fn render_panel(state: &ProgressState, frame: usize) -> Vec<String> {
    let result_lines: Vec<(&str, &str)> = state
        .result
        .as_ref()
        .map(|result| {
            result
                .lines
                .iter()
                .map(|line| match line.split_once(": ") {
                    Some((label, value)) => (label, value),
                    None => ("", line.as_str()),
                })
                .collect()
        })
        .unwrap_or_default();
    let area = Rect::new(
        0,
        0,
        PANEL_WIDTH,
        panel_height(result_lines.len(), state.finished),
    );
    let mut buffer = Buffer::empty(area);
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .title(" TAKUMI VID DL ")
        .title_style(header_style())
        .border_style(Style::default().fg(Color::White))
        .render(area, &mut buffer);

    let inner = Rect::new(area.x + 1, area.y + 1, area.width - 2, area.height - 2);
    let content = Rect::new(inner.x + 1, inner.y, CONTENT_WIDTH as u16, 1);
    let mut y = inner.y;

    render_row(&mut buffer, content.x, y, content.width, banner_line());
    y += 1;
    draw_divider(&mut buffer, area, y, " Progress ");
    y += 1;

    for (stage, status) in &state.stages {
        render_row(
            &mut buffer,
            content.x,
            y,
            content.width,
            stage_line(*stage, status, frame),
        );
        y += 1;
    }

    if state.finished {
        draw_divider(&mut buffer, area, y, " Result ");
        y += 1;
        for (label, value) in result_lines {
            render_row(
                &mut buffer,
                content.x,
                y,
                content.width,
                result_line(label, value),
            );
            y += 1;
        }
        draw_divider(&mut buffer, area, y, " Summary ");
        y += 1;
        render_row(
            &mut buffer,
            content.x,
            y,
            content.width,
            summary_line(state),
        );
    }

    apply_background(&mut buffer, area);
    buffer_lines(&buffer, area)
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
        tokio::select! {
            changed = rx.changed() => {
                if changed.is_err() { break; }
            }
            _ = ticker.tick() => { frame += 1; }
        }
        let done = {
            let state = rx.borrow_and_update();
            writer.draw(&render_panel(&state, frame))?;
            state.finished
        };
        if done {
            break;
        }
    }
    Ok(())
}

async fn run_plain(rx: &mut watch::Receiver<ProgressState>) -> Result<()> {
    let mut printed = vec![false; Stage::ALL.len()];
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
            (state.finished, state.error.clone(), state.result.clone())
        };

        if snapshot.0 {
            if let Some(error) = snapshot.1 {
                println!("error: {error}");
            } else if let Some(result) = snapshot.2 {
                for line in result.lines {
                    println!("{line}");
                }
            }
            break;
        }
        if rx.changed().await.is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::ResultData;
    use std::time::Duration;

    fn strip_ansi(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\u{1b}' {
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    fn completed_state() -> ProgressState {
        let mut state = ProgressState::default();
        for (index, (_, status)) in state.stages.iter_mut().enumerate() {
            *status = if index == 5 {
                StageStatus::Skipped
            } else {
                StageStatus::Success
            };
        }
        state.finish_success(ResultData {
            lines: vec![
                "platform: windows-x64".into(),
                "runtime directory: D:\\mycode\\takumi-vid-dl\\target\\debug\\.takumi-vid-dl\\runtime".into(),
                "Node.js: v26.13.1".into(),
                "FFmpeg: ffmpeg version n9.0.2-982-g836df4e858-20261126 Copyright".into(),
                "ffprobe: ffprobe version n9.0.2-982-g836df4e858-20261126 Copyright".into(),
                "yt-dlp: 2026.11.24.232653".into(),
            ],
            elapsed: Duration::from_millis(1200),
        });
        state
    }

    fn failed_state() -> ProgressState {
        let mut state = ProgressState::default();
        state.set(Stage::OsDetection, StageStatus::Success);
        state.set(
            Stage::RuntimeDownload,
            StageStatus::Failed("network down".into()),
        );
        state.abort_pending();
        state.finish_error(
            "network down".into(),
            ResultData {
                lines: vec!["platform: windows-x64".into()],
                elapsed: Duration::from_millis(900),
            },
        );
        state
    }

    #[test]
    fn failure_panel_shows_halt_and_partial_result() {
        let text = strip_ansi(&render_panel(&failed_state(), 0).join("\n"));
        assert!(text.contains("✗"));
        assert!(text.contains("network down"));
        assert!(text.contains("halt"));
        assert!(text.contains("FAILED"));
        assert!(text.contains("Platform"));
        assert!(text.contains("windows-x64"));
        assert!(text.contains("1/8 stages"));
        assert!(!text.contains("wait"));
    }

    #[test]
    fn panel_has_double_border_banner_and_braille_spinner() {
        let mut state = ProgressState::default();
        state.set(Stage::RuntimeDownload, StageStatus::Running);
        let lines = render_panel(&state, 0);
        let text = strip_ansi(&lines.join("\n"));
        assert_eq!(lines.len(), panel_height(0, false) as usize);
        assert!(text.contains("╔"));
        assert!(text.contains("╝"));
        assert!(text.contains("TAKUMI VID DL"));
        assert!(text.contains("Runtime download"));
        assert!(SPINNER.iter().any(|frame| text.contains(frame)));
        assert!(!text.contains("Result"));
        assert!(!text.contains("Summary"));
    }

    #[test]
    fn panel_height_grows_with_result_and_summary() {
        assert_eq!(panel_height(0, false), 12);
        assert_eq!(panel_height(6, true), 21);
    }

    #[test]
    fn unified_panel_has_progress_result_and_summary() {
        let lines = render_panel(&completed_state(), 0);
        let text = strip_ansi(&lines.join("\n"));
        assert_eq!(lines.len(), panel_height(6, true) as usize);
        for expected in [
            "Progress",
            "Result",
            "Summary",
            "Platform",
            "Runtime",
            "Node.js",
            "FFmpeg",
            "ffprobe",
            "yt-dlp",
            "windows-x64",
            "2026.11.24.232653",
        ] {
            assert!(text.contains(expected), "missing {expected}");
        }
    }

    #[test]
    fn dashboard_has_banner_summary_and_status_badges() {
        let text = strip_ansi(&render_panel(&completed_state(), 0).join("\n"));
        assert!(text.contains("portable runtime bootstrap"));
        assert!(text.contains(VERSION));
        assert!(text.contains("READY"));
        assert!(text.contains("8/8 stages"));
        assert!(text.contains("1 skipped"));
        assert!(text.contains("elapsed 1.2s"));
        assert_eq!(text.matches("done").count(), 7);
    }

    #[test]
    fn whole_panel_has_unified_background() {
        let lines = render_panel(&completed_state(), 0);
        let background = format!("\x1b[48;2;{};{};{}m", 16, 18, 28);
        for (y, line) in lines.iter().enumerate() {
            assert!(line.contains(&background), "line {y} lacks background");
        }
    }

    #[test]
    fn ansi_escapes_are_sgr_only() {
        let text = render_panel(&completed_state(), 0).join("\n");
        assert!(!text.contains("\x1b[2J"));
        assert!(!text.contains("\x1b[H"));
        let mut rest = text.as_str();
        while let Some(index) = rest.find('\u{1b}') {
            rest = &rest[index + 1..];
            let end = rest
                .find(|c: char| c.is_ascii_alphabetic())
                .expect("SGR terminator");
            assert_eq!(rest.as_bytes()[end], b'm');
            rest = &rest[end + 1..];
        }
    }

    #[test]
    fn panel_writer_redraws_only_previous_panel_height() {
        let mut buffer = Vec::new();
        write!(buffer, "prompt line\n").unwrap();
        {
            let mut writer = PanelWriter::new(&mut buffer);
            writer
                .draw(&render_panel(&ProgressState::default(), 0))
                .unwrap();
            writer.draw(&render_panel(&completed_state(), 0)).unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.starts_with("prompt line\n"));
        assert!(output.contains(&format!("\x1b[{}A", panel_height(0, false))));
        assert!(output.ends_with("\r\n"));
    }

    #[test]
    fn identical_panel_is_not_drawn_twice() {
        let mut buffer = Vec::new();
        {
            let mut writer = PanelWriter::new(&mut buffer);
            let lines = render_panel(&ProgressState::default(), 0);
            writer.draw(&lines).unwrap();
            writer.draw(&lines).unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output.matches("TAKUMI VID DL").count(), 1);
    }

    #[tokio::test]
    async fn run_panel_exits_on_finished_state() {
        for (state, marker) in [(completed_state(), "READY"), (failed_state(), "FAILED")] {
            let (_tx, rx) = watch::channel(state);
            let mut rx = rx;
            let mut buffer = Vec::new();
            run_panel(
                &mut rx,
                PanelWriter::new(&mut buffer),
                Duration::from_millis(1),
            )
            .await
            .unwrap();
            let output = String::from_utf8(buffer).unwrap();
            assert!(output.contains(marker), "final panel must show {marker}");
            assert_eq!(output.matches("TAKUMI VID DL").count(), 1);
        }
    }

    #[tokio::test]
    async fn run_plain_closes_when_channel_closes() {
        let (tx, rx) = watch::channel(ProgressState::default());
        drop(tx);
        run(rx).await.unwrap();
    }
}
