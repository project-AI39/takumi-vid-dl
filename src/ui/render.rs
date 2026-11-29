use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Widget};

use crate::core::progress::{
    DownloadDisplay, DownloadIssueLevel, ProgressState, ResultRow, Stage, StageStatus,
};

const PANEL_WIDTH: u16 = 144;
const PANEL_BG: Color = Color::Rgb(16, 18, 28);
const BRIGHT_MAGENTA: Color = Color::Rgb(255, 140, 220);
const LABEL_WIDTH: usize = 16;
pub(crate) const CONTENT_WIDTH: usize = (PANEL_WIDTH as usize) - 4;
const VALUE_WIDTH: usize = CONTENT_WIDTH - LABEL_WIDTH - 2;
pub(crate) const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
pub(crate) const VERSION: &str = "v0.1.0";
const TAGLINE: &str = "portable video downloader";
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

fn is_wide_char(ch: char) -> bool {
    let code = ch as u32;
    (0x2e80..=0x9fff).contains(&code)
        || (0xac00..=0xd7af).contains(&code)
        || (0xf900..=0xfaff).contains(&code)
        || (0xfe30..=0xfe6f).contains(&code)
        || (0xff00..=0xff60).contains(&code)
        || (0xffe0..=0xffe6).contains(&code)
}

fn buffer_lines(buffer: &Buffer, area: Rect) -> Vec<String> {
    let mut lines = Vec::with_capacity(area.height as usize);
    for y in area.y..area.bottom() {
        let mut line = String::new();
        let mut run = String::new();
        let mut current_style = Style::default();
        let mut has_run = false;
        let mut previous_wide = false;
        for x in area.x..area.right() {
            if let Some(cell) = buffer.cell((x, y)) {
                let symbol = cell.symbol();
                if symbol == " " && previous_wide {
                    previous_wide = false;
                    continue;
                }
                previous_wide = symbol.chars().next().map(is_wide_char).unwrap_or(false);
                let style = cell.style();
                if has_run && style != current_style {
                    line.push_str(&styled_run(&run, current_style));
                    run.clear();
                }
                current_style = style;
                run.push_str(symbol);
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

pub(crate) fn panel_height(results: usize, finished: bool) -> u16 {
    let mut inner = 1 + 1 + Stage::ALL.len();
    if finished {
        inner += 1 + results + 1 + 1;
    }
    (inner + 2) as u16
}

/// bootstrap の高さにダウンロード3セクション分を足した高さ。
pub(crate) fn panel_height_with_download(
    results: usize,
    finished: bool,
    download: Option<&DownloadDisplay>,
) -> u16 {
    let mut height = panel_height(results, finished) as usize;
    if let Some(download) = download {
        height += 1
            + download.command_lines.len()
            + 1
            + download.logs.len()
            + 1
            + download.issues.len()
            + 1;
    }
    height as u16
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

fn text_line(text: &str, style: Style) -> Line<'static> {
    Line::from(vec![Span::styled(text.to_string(), style)])
}

fn download_result_line(label: &str) -> Line<'static> {
    let (marker, style) = if label.starts_with("エラー") {
        (
            "✗",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )
    } else if label.starts_with("問題あり") {
        (
            "●",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (
            "●",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    };
    text_line(&format!("{marker} {label}"), style)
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

fn result_line(row: &ResultRow) -> Line<'static> {
    let name = row.key.panel_label();
    let shown = fit_value(row.display_value());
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
    let result_rows: &[ResultRow] = state
        .result
        .as_ref()
        .map_or(&[], |result| result.rows.as_slice());
    let area = Rect::new(
        0,
        0,
        PANEL_WIDTH,
        panel_height_with_download(result_rows.len(), state.finished, state.download.as_ref()),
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
    draw_divider(&mut buffer, area, y, " Bootstrap ");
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
        draw_divider(&mut buffer, area, y, " Runtime ");
        y += 1;
        for row in result_rows {
            render_row(&mut buffer, content.x, y, content.width, result_line(row));
            y += 1;
        }
        draw_divider(&mut buffer, area, y, " Status ");
        y += 1;
        render_row(
            &mut buffer,
            content.x,
            y,
            content.width,
            summary_line(state),
        );
        y += 1;
    }

    if let Some(download) = &state.download {
        draw_divider(&mut buffer, area, y, " yt-dlp Command ");
        y += 1;
        for line in &download.command_lines {
            render_row(
                &mut buffer,
                content.x,
                y,
                content.width,
                text_line(line, Style::default().fg(BRIGHT_MAGENTA)),
            );
            y += 1;
        }

        draw_divider(&mut buffer, area, y, " yt-dlp Output ");
        y += 1;
        for line in &download.logs {
            render_row(
                &mut buffer,
                content.x,
                y,
                content.width,
                text_line(line, Style::default().fg(Color::White)),
            );
            y += 1;
        }

        draw_divider(&mut buffer, area, y, " Download Status ");
        y += 1;
        for issue in &download.issues {
            let style = match issue.level {
                DownloadIssueLevel::Error => Style::default().fg(Color::Red),
                DownloadIssueLevel::Warning => Style::default().fg(Color::Yellow),
            };
            render_row(
                &mut buffer,
                content.x,
                y,
                content.width,
                text_line(&format!("! {}", issue.text), style),
            );
            y += 1;
        }
        render_row(
            &mut buffer,
            content.x,
            y,
            content.width,
            download_result_line(download.result.as_deref().unwrap_or("running")),
        );
    }

    apply_background(&mut buffer, area);
    buffer_lines(&buffer, area)
}
