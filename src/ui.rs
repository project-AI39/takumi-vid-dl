use std::collections::BTreeMap;
use std::future::Future;
use std::io::{stdout, IsTerminal, Write};
use std::time::{Duration, Instant};

use anyhow::Result;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget};
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TryRecvError;

const PANEL_WIDTH: u16 = 96;
const PANEL_BG: Color = Color::Rgb(16, 18, 28);
const BRIGHT_MAGENTA: Color = Color::Rgb(255, 140, 220);
const LABEL_WIDTH: usize = 16;
const CONTENT_WIDTH: usize = (PANEL_WIDTH as usize) - 4;
const VALUE_WIDTH: usize = CONTENT_WIDTH - LABEL_WIDTH - 2;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const STAGES: [&str; 7] = [
    "OS detection",
    "Runtime download",
    "Runtime checksum",
    "Runtime extract",
    "Runtime install",
    "yt-dlp download",
    "Version check",
];
const VERSION: &str = "v0.1.0";
const TAGLINE: &str = "portable runtime bootstrap";

#[derive(Clone, Debug)]
pub enum StageEvent {
    Started(String),
    Finished(String),
    Failed(String, String),
}

#[derive(Clone, Debug)]
pub enum Event {
    Stage(StageEvent),
    Log(String),
}

#[derive(Clone, Debug, PartialEq)]
enum StageStatus {
    Pending,
    Running,
    Success,
    Skipped,
    Failed(String),
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    stages: BTreeMap<String, StageStatus>,
    active: Option<String>,
    frame: usize,
    logs: Vec<String>,
    finished: bool,
    elapsed: Duration,
}

pub struct PanelWriter<W: Write> {
    writer: W,
    rendered: bool,
    last_height: usize,
    last_lines: Vec<String>,
}

impl Snapshot {
    /// bootstrap が完了した時点で未着手の段階は「実行不要だった」とみなし、
    /// wait のまま残さず skip として確定する。
    fn settle(&mut self) {
        for status in self.stages.values_mut() {
            if matches!(status, StageStatus::Pending) {
                *status = StageStatus::Skipped;
            }
        }
        for label in STAGES {
            self.stages
                .entry(label.to_string())
                .or_insert(StageStatus::Skipped);
        }
    }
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
        Some(Color::LightCyan) => "\x1b[96m",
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

/// 長い値はパスなら末尾、それ以外は先頭を残してパネル幅に収める。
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

fn result_rows(snapshot: &Snapshot) -> Vec<(String, String)> {
    snapshot
        .logs
        .iter()
        .map(|line| match line.split_once(": ") {
            Some((label, value)) => (label.to_string(), value.to_string()),
            None => (String::new(), line.clone()),
        })
        .collect()
}

fn success_count(snapshot: &Snapshot) -> usize {
    snapshot
        .stages
        .values()
        .filter(|status| matches!(status, StageStatus::Success))
        .count()
}

fn skipped_count(snapshot: &Snapshot) -> usize {
    snapshot
        .stages
        .values()
        .filter(|status| matches!(status, StageStatus::Skipped))
        .count()
}

fn has_failure(snapshot: &Snapshot) -> bool {
    snapshot
        .stages
        .values()
        .any(|status| matches!(status, StageStatus::Failed(_)))
}

fn panel_height(results: usize, finished: bool) -> u16 {
    let mut inner = 1 + 1 + STAGES.len();
    if finished {
        inner += 1 + results + 1 + 1;
    }
    (inner + 2) as u16
}

fn apply_panel_background(buffer: &mut Buffer, area: Rect) {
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

fn stage_line(
    label: &str,
    status: &StageStatus,
    frame: usize,
    failed_reason: Option<&str>,
) -> Line<'static> {
    let (marker, marker_style) = status_marker(status, frame);
    let (badge, badge_style) = status_badge(status);
    let text = match (status, failed_reason) {
        (StageStatus::Failed(_), Some(reason)) => format!("{label} - {reason}"),
        _ => label.to_string(),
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

fn summary_line(snapshot: &Snapshot) -> Line<'static> {
    let failed = has_failure(snapshot);
    let (mark, mark_style, state, state_style) = if failed {
        (
            "●",
            Style::default().fg(Color::Red),
            "FAILED",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )
    } else {
        (
            "●",
            Style::default().fg(Color::Green),
            "READY",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    };
    let resolved = success_count(snapshot) + skipped_count(snapshot);
    let skipped = skipped_count(snapshot);
    let secs = snapshot.elapsed.as_secs_f64();
    let detail = if skipped > 0 {
        format!("{resolved}/{STAGE_COUNT} stages   {skipped} skipped   elapsed {secs:.1}s")
    } else {
        format!("{resolved}/{STAGE_COUNT} stages   elapsed {secs:.1}s")
    };
    let fixed = 2 + state.chars().count() + STAGE_COUNT + 3 + detail.chars().count();
    let gap = CONTENT_WIDTH.saturating_sub(fixed).max(3);
    let meter: Vec<Span<'static>> = (0..STAGE_COUNT)
        .map(|index| {
            if index < resolved {
                Span::styled("▰", Style::default().fg(Color::Green))
            } else {
                Span::styled("▱", Style::default().fg(Color::Gray))
            }
        })
        .collect();
    let mut spans = vec![
        Span::styled(format!("{mark} "), mark_style),
        Span::styled(state.to_string(), state_style),
        Span::raw(" ".repeat(gap)),
    ];
    spans.extend(meter);
    spans.push(Span::raw("   ".to_string()));
    spans.push(Span::styled(detail, Style::default().fg(Color::Gray)));
    Line::from(spans)
}

const STAGE_COUNT: usize = STAGES.len();

fn render_panel_buffer(snapshot: &Snapshot) -> Vec<String> {
    let rows = if snapshot.finished {
        result_rows(snapshot)
    } else {
        Vec::new()
    };
    let area = Rect::new(
        0,
        0,
        PANEL_WIDTH,
        panel_height(rows.len(), snapshot.finished),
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

    for label in STAGES {
        let status = snapshot
            .stages
            .get(label)
            .cloned()
            .unwrap_or(StageStatus::Pending);
        let reason = match &status {
            StageStatus::Failed(reason) => Some(reason.as_str()),
            _ => None,
        };
        render_row(
            &mut buffer,
            content.x,
            y,
            content.width,
            stage_line(label, &status, snapshot.frame, reason),
        );
        y += 1;
    }

    if snapshot.finished {
        draw_divider(&mut buffer, area, y, " Result ");
        y += 1;
        for (label, value) in rows {
            render_row(
                &mut buffer,
                content.x,
                y,
                content.width,
                result_line(&label, &value),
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
            summary_line(snapshot),
        );
    }

    apply_panel_background(&mut buffer, area);
    buffer_lines(&buffer, area)
}

fn apply_stage_event(snapshot: &mut Snapshot, event: StageEvent) -> Vec<String> {
    match event {
        StageEvent::Started(label) => {
            snapshot.stages.insert(label.clone(), StageStatus::Running);
            snapshot.active = Some(label);
            snapshot.frame = 0;
        }
        StageEvent::Finished(label) => {
            snapshot.stages.insert(label.clone(), StageStatus::Success);
            if snapshot.active.as_deref() == Some(label.as_str()) {
                snapshot.active = None;
            }
        }
        StageEvent::Failed(label, reason) => {
            snapshot
                .stages
                .insert(label.clone(), StageStatus::Failed(reason.clone()));
            if snapshot.active.as_deref() == Some(label.as_str()) {
                snapshot.active = None;
            }
            return vec![format!("error - {label}: {reason}")];
        }
    }
    Vec::new()
}

fn stage_finished_line(label: &str) -> String {
    format!("ok - {label}")
}

pub async fn run<T>(rx: &mut mpsc::Receiver<Event>, task: T) -> Result<Vec<String>>
where
    T: Future<Output = Result<Vec<String>>>,
{
    tokio::pin!(task);
    let started = Instant::now();

    if !stdout().is_terminal() {
        let mut events_open = true;
        loop {
            if events_open {
                tokio::select! {
                    event = rx.recv() => {
                        match event {
                            Some(Event::Stage(StageEvent::Finished(label))) => {
                                println!("{}", stage_finished_line(&label));
                            }
                            Some(Event::Stage(StageEvent::Failed(label, reason))) => {
                                println!("error - {label}: {reason}");
                            }
                            Some(_) => {}
                            None => events_open = false,
                        }
                    }
                    result = &mut task => {
                        let completed = result;
                        if let Ok(lines) = &completed {
                            for line in lines {
                                println!("{line}");
                            }
                        }
                        return completed;
                    }
                }
            } else {
                let completed = task.await;
                if let Ok(lines) = &completed {
                    for line in lines {
                        println!("{line}");
                    }
                }
                return completed;
            }
        }
    }

    let mut writer = PanelWriter::new(stdout());
    let mut snapshot = Snapshot::default();
    writer.draw(&render_panel_buffer(&snapshot))?;
    let mut ticker = tokio::time::interval(std::time::Duration::from_millis(120));
    let mut events_open;

    loop {
        events_open = loop {
            match rx.try_recv() {
                Ok(Event::Stage(event)) => {
                    apply_stage_event(&mut snapshot, event);
                }
                Ok(Event::Log(message)) => snapshot.logs.push(message),
                Err(TryRecvError::Empty) => break true,
                Err(TryRecvError::Disconnected) => break false,
            }
        };
        writer.draw(&render_panel_buffer(&snapshot))?;

        if events_open {
            tokio::select! {
                event = rx.recv() => {
                    match event {
                        Some(Event::Stage(event)) => {
                            apply_stage_event(&mut snapshot, event);
                        }
                        Some(Event::Log(message)) => snapshot.logs.push(message),
                        None => {}
                    }
                }
                _ = ticker.tick() => {
                    if snapshot.active.is_some() {
                        snapshot.frame += 1;
                    }
                }
                result = &mut task => {
                    loop {
                        match rx.try_recv() {
                            Ok(Event::Stage(event)) => { apply_stage_event(&mut snapshot, event); }
                            Ok(Event::Log(message)) => snapshot.logs.push(message),
                            Err(_) => break,
                        }
                    }
                    let completed = result;
                    if snapshot.logs.is_empty() {
                        snapshot.logs = completed.as_ref().cloned().unwrap_or_default();
                    }
                    snapshot.finished = true;
                    snapshot.settle();
                    snapshot.elapsed = started.elapsed();
                    writer.draw(&render_panel_buffer(&snapshot))?;
                    return completed;
                }
            }
        } else {
            let completed = task.await;
            if snapshot.logs.is_empty() {
                snapshot.logs = completed.as_ref().cloned().unwrap_or_default();
            }
            snapshot.finished = true;
            snapshot.settle();
            snapshot.elapsed = started.elapsed();
            writer.draw(&render_panel_buffer(&snapshot))?;
            return completed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn completed_snapshot() -> Snapshot {
        let mut snapshot = Snapshot::default();
        for label in STAGES {
            apply_stage_event(&mut snapshot, StageEvent::Started(label.into()));
            apply_stage_event(&mut snapshot, StageEvent::Finished(label.into()));
        }
        snapshot.logs = vec![
            "platform: windows-x64".into(),
            "runtime directory: D:\\mycode\\takumi-vid-dl\\target\\debug\\.takumi-vid-dl\\runtime"
                .into(),
            "Node.js: v26.13.1".into(),
            "FFmpeg: ffmpeg version n9.0.2-982-g836df4e858-20261126 Copyright".into(),
            "ffprobe: ffprobe version n9.0.2-982-g836df4e858-20261126 Copyright".into(),
            "yt-dlp: 2026.11.24.232653".into(),
        ];
        snapshot.finished = true;
        snapshot.elapsed = Duration::from_millis(1200);
        snapshot
    }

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

    #[test]
    fn panel_buffer_has_double_border_stages_and_braille_spinner() {
        let mut snapshot = Snapshot::default();
        snapshot
            .stages
            .insert("Runtime download".into(), StageStatus::Running);
        snapshot.active = Some("Runtime download".into());
        let lines = render_panel_buffer(&snapshot);
        let text = strip_ansi(&lines.join("\n"));
        assert_eq!(lines.len(), panel_height(0, false) as usize);
        assert!(text.contains("╔"));
        assert!(text.contains("╝"));
        assert!(text.contains("TAKUMI VID DL"));
        assert!(text.contains("Progress"));
        assert!(text.contains("Runtime download"));
        assert!(SPINNER.iter().any(|frame| text.contains(frame)));
        assert!(!text.contains("Result"));
        assert!(!text.contains("Summary"));
    }

    #[test]
    fn panel_height_grows_with_result_and_summary() {
        let base = panel_height(0, false);
        let final_height = panel_height(6, true);
        assert_eq!(base, 11);
        assert_eq!(final_height, 20);
        assert!(final_height > base);
    }

    #[test]
    fn unified_panel_has_progress_and_result_sections() {
        let lines = render_panel_buffer(&completed_snapshot());
        let text = strip_ansi(&lines.join("\n"));
        assert_eq!(lines.len(), panel_height(6, true) as usize);
        assert!(text.contains("Progress"));
        assert!(text.contains("Result"));
        assert!(text.contains("Summary"));
        assert!(text.contains("Platform"));
        assert!(text.contains("Runtime"));
        assert!(text.contains("Node.js"));
        assert!(text.contains("FFmpeg"));
        assert!(text.contains("ffprobe"));
        assert!(text.contains("yt-dlp"));
        assert!(text.contains("windows-x64"));
        assert!(text.contains("2026.11.24.232653"));
    }

    #[test]
    fn dashboard_has_banner_summary_and_status_badges() {
        let text = strip_ansi(&render_panel_buffer(&completed_snapshot()).join("\n"));
        assert!(text.contains("portable runtime bootstrap"));
        assert!(text.contains(VERSION));
        assert!(text.contains("READY"));
        assert!(text.contains("7/7 stages"));
        assert!(text.contains("elapsed 1.2s"));
        assert!(text.contains("✓"));
        assert_eq!(text.matches("done").count(), STAGES.len());
    }

    #[test]
    fn failure_shows_error_symbol_and_failed_summary() {
        let mut snapshot = completed_snapshot();
        snapshot.stages.insert(
            "yt-dlp download".into(),
            StageStatus::Failed("asset not found".into()),
        );
        snapshot.logs.push("error: asset not found".into());
        let text = strip_ansi(&render_panel_buffer(&snapshot).join("\n"));
        assert!(text.contains("✗"));
        assert!(text.contains("FAILED"));
        assert!(text.contains("yt-dlp download - asset not found"));
        assert!(text.contains("error"));
    }

    #[test]
    fn skipped_stages_are_shown_as_skip_in_summary() {
        let mut snapshot = Snapshot::default();
        for label in ["OS detection", "Version check"] {
            apply_stage_event(&mut snapshot, StageEvent::Started(label.into()));
            apply_stage_event(&mut snapshot, StageEvent::Finished(label.into()));
        }
        snapshot.finished = true;
        snapshot.settle();
        snapshot.elapsed = Duration::from_millis(1600);
        let text = strip_ansi(&render_panel_buffer(&snapshot).join("\n"));
        assert_eq!(skipped_count(&snapshot), 5);
        assert_eq!(text.matches("skip ").count(), 5);
        assert_eq!(text.matches("↷").count(), 5);
        assert!(text.contains("7/7 stages"));
        assert!(text.contains("5 skipped"));
        assert!(text.contains("elapsed 1.6s"));
        assert!(!text.contains("wait"));
    }

    #[test]
    fn badges_accents_and_meter_use_utf8_symbols_and_sgr() {
        let text = render_panel_buffer(&completed_snapshot()).join("\n");
        let plain = strip_ansi(&text);
        assert!(plain.contains("▎"));
        assert!(plain.contains("→ "));
        assert_eq!(plain.matches("▰").count(), STAGE_COUNT);
        assert!(
            text.contains("\x1b[42m"),
            "done badge needs green background"
        );
        assert!(
            text.contains("\x1b[30m"),
            "done badge needs dark foreground"
        );
    }

    #[test]
    fn border_and_headers_contrast_with_background() {
        let text = render_panel_buffer(&completed_snapshot()).join("\n");
        let plain = strip_ansi(&text);
        assert!(plain.contains("╔"));
        assert!(plain.contains("╠"));
        assert!(plain.contains("═"));
        assert!(text.contains("\x1b[97m"), "border should be bright white");
        assert!(text.contains("\x1b[93m"), "headers should be bright gold");
        assert!(
            text.contains("\x1b[38;2;255;140;220m"),
            "values should use bright 24bit magenta"
        );
    }

    #[test]
    fn whole_panel_has_unified_background() {
        let lines = render_panel_buffer(&completed_snapshot());
        let background = format!("\x1b[48;2;{};{};{}m", 16, 18, 28);
        assert_eq!(lines.len(), panel_height(6, true) as usize);
        for (y, line) in lines.iter().enumerate() {
            assert!(
                line.contains(&background),
                "line {y} needs the card background: {line}"
            );
        }
    }

    #[test]
    fn ansi_escapes_are_sgr_only() {
        let text = render_panel_buffer(&completed_snapshot()).join("\n");
        assert!(!text.contains("\x1b[2J"));
        assert!(!text.contains("\x1b[H"));
        let mut rest = text.as_str();
        while let Some(index) = rest.find('\u{1b}') {
            rest = &rest[index + 1..];
            let end = rest
                .find(|c: char| c.is_ascii_alphabetic())
                .expect("SGR terminator");
            assert_eq!(rest.as_bytes()[end], b'm', "only SGR escapes are allowed");
            rest = &rest[end + 1..];
        }
    }

    #[test]
    fn result_values_fit_panel_width() {
        let rows = result_rows(&completed_snapshot());
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[0].0, "platform");
        assert_eq!(pretty_label(&rows[1].0), "Runtime");
        let fitted = fit_value(&rows[1].1);
        assert_eq!(fitted, rows[1].1);
        assert!(fitted.ends_with("runtime"));
        for (_, value) in rows {
            assert!(fit_value(&value).chars().count() <= VALUE_WIDTH);
        }
        let panel = strip_ansi(&render_panel_buffer(&completed_snapshot()).join("\n"));
        assert!(!panel.contains('…'), "values should fit without truncation");
        assert!(!panel.contains("Copyright"));
    }

    #[test]
    fn panel_lines_fit_declared_width() {
        let lines = render_panel_buffer(&completed_snapshot());
        assert_eq!(lines.len(), panel_height(6, true) as usize);
        for line in lines {
            assert_eq!(strip_ansi(&line).chars().count(), PANEL_WIDTH as usize);
        }
    }

    #[test]
    fn panel_writer_redraws_only_previous_panel_height() {
        let mut buffer = Vec::new();
        write!(buffer, "prompt line\n").unwrap();
        {
            let mut writer = PanelWriter::new(&mut buffer);
            let before = render_panel_buffer(&Snapshot::default());
            writer.draw(&before).unwrap();
            let after = render_panel_buffer(&completed_snapshot());
            writer.draw(&after).unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.starts_with("prompt line\n"));
        assert!(output.contains(&format!("\x1b[{}A", panel_height(0, false))));
        assert!(!output.contains("\x1b[2J"));
        assert!(!output.contains("\x1b[H"));
        assert!(output.ends_with("\r\n"));
    }

    #[test]
    fn identical_panel_is_not_drawn_twice() {
        let mut buffer = Vec::new();
        {
            let mut writer = PanelWriter::new(&mut buffer);
            let lines = render_panel_buffer(&Snapshot::default());
            writer.draw(&lines).unwrap();
            writer.draw(&lines).unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        assert_eq!(output.matches("TAKUMI VID DL").count(), 1);
    }

    #[test]
    fn stage_events_update_panel_state() {
        let mut snapshot = Snapshot::default();
        apply_stage_event(
            &mut snapshot,
            StageEvent::Started("Runtime download".into()),
        );
        assert_eq!(
            snapshot.stages.get("Runtime download"),
            Some(&StageStatus::Running)
        );
        apply_stage_event(
            &mut snapshot,
            StageEvent::Finished("Runtime download".into()),
        );
        assert_eq!(
            snapshot.stages.get("Runtime download"),
            Some(&StageStatus::Success)
        );
        assert!(snapshot.active.is_none());
    }

    #[test]
    fn failed_stage_is_shown_once() {
        let mut snapshot = Snapshot::default();
        let errors = apply_stage_event(
            &mut snapshot,
            StageEvent::Failed("yt-dlp download".into(), "asset not found".into()),
        );
        assert_eq!(errors, vec!["error - yt-dlp download: asset not found"]);
        assert!(matches!(
            snapshot.stages.get("yt-dlp download"),
            Some(StageStatus::Failed(_))
        ));
    }

    #[tokio::test]
    async fn ui_run_returns_task_result_without_tty() {
        let (_tx, mut rx) = mpsc::channel(4);
        let lines = run(&mut rx, async { Ok(vec!["done".to_string()]) })
            .await
            .unwrap();
        assert_eq!(lines, vec!["done"]);
    }
}
