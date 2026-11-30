use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers, MouseEventKind};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::{event_to_nav, Button, Nav};

#[cfg(test)]
mod tests;

pub const LIST_ROWS: usize = 10;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OptionEntry {
    pub section: String,
    pub short: Option<String>,
    pub long: String,
    pub metavar: Option<String>,
    pub description: Vec<String>,
}

impl OptionEntry {
    fn label(&self) -> String {
        match &self.metavar {
            Some(metavar) => format!("--{} {}", self.long, metavar),
            None => format!("--{}", self.long),
        }
    }
}

/// yt-dlp --help のテキストをオプション項目へパースする。
pub fn parse_help(text: &str) -> Vec<OptionEntry> {
    let mut entries: Vec<OptionEntry> = Vec::new();
    let mut section = String::new();

    for raw in text.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        let trimmed = raw.trim_end();

        if indent == 2 && trimmed.ends_with(':') {
            section = trimmed.trim().trim_end_matches(':').to_string();
            continue;
        }
        if indent == 4 && raw.trim_start().starts_with('-') {
            let body = raw.trim_start();
            let split = body
                .char_indices()
                .zip(body.char_indices().skip(1))
                .find(|((_, first), (_, second))| *first == ' ' && *second == ' ')
                .map(|((index, _), _)| index)
                .unwrap_or(body.len());
            let option_part = body[..split].trim();
            let description = body[split..].trim();

            let mut short = None;
            let mut long = None;
            let mut metavar = None;
            for token in option_part.split(", ") {
                let mut words = token.split_whitespace();
                let flag = words.next().unwrap_or("");
                let rest: Vec<&str> = words.collect();
                if let Some(value) = flag.strip_prefix("--") {
                    long = Some(value.to_string());
                    if let Some(first) = rest.first() {
                        metavar = Some(first.to_string());
                    }
                } else if flag.starts_with('-') {
                    short = Some(flag.to_string());
                }
            }
            if let Some(long) = long {
                entries.push(OptionEntry {
                    section: section.clone(),
                    short,
                    long,
                    metavar,
                    description: if description.is_empty() {
                        Vec::new()
                    } else {
                        vec![description.to_string()]
                    },
                });
            }
            continue;
        }
        if indent >= 30 {
            if let Some(last) = entries.last_mut() {
                last.description.push(trimmed.trim().to_string());
            }
        }
    }
    entries
}

/// bootstrap 済みの yt-dlp から --help を取得する。
pub fn fetch_help(path: &Path) -> Result<String> {
    let output = Command::new(path)
        .arg("--help")
        .output()
        .with_context(|| format!("cannot run --help: {}", path.display()))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(text)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Focus {
    List,
    Input,
}

#[derive(Clone, Debug)]
pub struct OptionsState {
    pub entries: Vec<OptionEntry>,
    pub selected: usize,
    pub scroll: usize,
    pub focus: Focus,
    pub input: String,
    pub cursor: usize,
    pub selection: Option<(usize, usize)>,
    pub help_loaded: bool,
}

impl Default for OptionsState {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            selected: 0,
            scroll: 0,
            focus: Focus::List,
            input: String::new(),
            cursor: 0,
            selection: None,
            help_loaded: false,
        }
    }
}

impl OptionsState {
    fn chars(&self) -> Vec<char> {
        self.input.chars().collect()
    }

    fn set_chars(&mut self, chars: Vec<char>) {
        self.input = chars.into_iter().collect();
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.entries.is_empty() {
            return;
        }
        let count = self.entries.len() as isize;
        let next = (self.selected as isize + delta).clamp(0, count - 1) as usize;
        self.selected = next;
        if self.selected < self.scroll {
            self.scroll = self.selected;
        }
        if self.selected >= self.scroll + LIST_ROWS {
            self.scroll = self.selected + 1 - LIST_ROWS;
        }
    }

    pub fn insert_selected(&mut self) {
        let Some(entry) = self.entries.get(self.selected) else {
            return;
        };
        let flag = format!("--{}", entry.long);
        let mut chars = self.chars();
        let append = if let Some(metavar) = &entry.metavar {
            format!(" {flag} <{metavar}>")
        } else {
            format!(" {flag}")
        };
        let start = chars.len() + 1;
        chars.extend(append.chars());
        self.selection = entry.metavar.as_ref().map(|metavar| {
            let begin = start + flag.chars().count() + 1;
            let end = begin + metavar.chars().count() + 2;
            (begin, end)
        });
        self.cursor = chars.len();
        self.set_chars(chars);
    }

    pub fn insert_char(&mut self, ch: char) {
        let mut chars = self.chars();
        if let Some((start, end)) = self.selection.take() {
            let replacement = vec![ch];
            chars.splice(start..end.min(chars.len()), replacement);
            self.cursor = (start + 1).min(chars.len());
        } else {
            let at = self.cursor.min(chars.len());
            chars.insert(at, ch);
            self.cursor = at + 1;
        }
        self.set_chars(chars);
    }

    pub fn backspace(&mut self) {
        let mut chars = self.chars();
        if let Some((start, end)) = self.selection.take() {
            if start < end.min(chars.len()) {
                chars.drain(start..end.min(chars.len()));
            }
            self.cursor = start.min(chars.len());
        } else if self.cursor > 0 {
            let at = self.cursor - 1;
            if at < chars.len() {
                chars.remove(at);
            }
            self.cursor = at;
        }
        self.set_chars(chars);
    }

    pub fn move_left(&mut self) {
        if self.selection.is_some() {
            self.selection = None;
            return;
        }
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        if self.selection.is_some() {
            self.cursor = self.selection.unwrap().1;
            self.selection = None;
            return;
        }
        let len = self.chars().len();
        self.cursor = (self.cursor + 1).min(len);
    }

    pub fn commit_token(&mut self) {
        self.selection = None;
    }

    pub fn command_preview(&self) -> String {
        let tokens = self.input.split_whitespace().collect::<Vec<_>>().join(" ");
        if tokens.is_empty() {
            "yt-dlp".to_string()
        } else {
            format!("yt-dlp {tokens}")
        }
    }
}

#[derive(Clone, Copy)]
pub struct OptionsAreas {
    pub list: Rect,
    pub description: Rect,
    pub command: Rect,
    pub input: Rect,
}

/// キャンバス内の領域を計算する。描画とマウス判定で共通使用する。
pub fn options_areas(area: Rect) -> OptionsAreas {
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);
    let columns = Layout::horizontal([
        Constraint::Length(40),
        Constraint::Length(2),
        Constraint::Min(0),
    ])
    .split(rows[1]);
    OptionsAreas {
        list: columns[0],
        description: columns[2],
        command: rows[2],
        input: rows[3],
    }
}

fn render_list(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let rows = Layout::horizontal([Constraint::Min(0), Constraint::Length(1)]).split(area);
    for row in 0..LIST_ROWS {
        let index = state.scroll + row;
        if index >= state.entries.len() {
            break;
        }
        let entry = &state.entries[index];
        let label = entry.label();
        let text: String = label
            .chars()
            .take(rows[0].width.saturating_sub(4) as usize)
            .collect();
        let selected = index == state.selected;
        let style = if selected {
            Style::default()
                .fg(Color::Black)
                .bg(Color::LightMagenta)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    format!("{:02} ", index + 1),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(text, style),
            ])),
            Rect::new(rows[0].x, rows[0].y + row as u16, rows[0].width, 1),
        );
    }
    if !state.entries.is_empty() {
        let total = state.entries.len();
        let thumb = (state.scroll * LIST_ROWS / total).min(LIST_ROWS - 1);
        for row in 0..LIST_ROWS {
            let symbol = if row == thumb { "█" } else { "│" };
            frame.render_widget(
                Paragraph::new(Span::styled(symbol, Style::default().fg(Color::DarkGray))),
                Rect::new(rows[1].x, rows[1].y + row as u16, 1, 1),
            );
        }
    }
}

fn render_description(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let Some(entry) = state.entries.get(state.selected) else {
        frame.render_widget(Paragraph::new("No options available"), area);
        return;
    };
    let mut lines = vec![Line::from(Span::styled(
        entry.label(),
        Style::default()
            .fg(Color::LightYellow)
            .add_modifier(Modifier::BOLD),
    ))];
    if let Some(short) = &entry.short {
        lines.push(Line::from(Span::styled(
            format!("alias: {short}"),
            Style::default().fg(Color::DarkGray),
        )));
    }
    lines.push(Line::from(Span::styled(
        entry.section.clone(),
        Style::default().fg(Color::Gray),
    )));
    lines.push(Line::from(""));
    for text in &entry.description {
        lines.push(Line::from(Span::styled(
            text.clone(),
            Style::default().fg(Color::White),
        )));
    }
    for (row, line) in lines.into_iter().enumerate() {
        if row >= area.height as usize {
            break;
        }
        frame.render_widget(
            Paragraph::new(line),
            Rect::new(area.x, area.y + row as u16, area.width, 1),
        );
    }
}

fn render_input_line(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let chars = state.chars();
    let mut spans = vec![Span::styled(
        "INPUT    ",
        Style::default().fg(Color::LightYellow),
    )];
    for (index, ch) in chars.iter().enumerate() {
        let selected = state
            .selection
            .map(|(start, end)| index >= start && index < end)
            .unwrap_or(false);
        let cursor = state.focus == Focus::Input && index == state.cursor;
        let text = ch.to_string();
        let style = if selected || cursor {
            Style::default().fg(Color::Black).bg(Color::LightMagenta)
        } else {
            Style::default().fg(Color::White)
        };
        spans.push(Span::styled(text, style));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// オプション画面を描画する。
pub fn render_options(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);
    frame.render_widget(
        Paragraph::new(Span::styled(
            "OPTIONS",
            Style::default()
                .fg(Color::LightYellow)
                .add_modifier(Modifier::BOLD),
        )),
        rows[0],
    );
    let areas = options_areas(area);
    render_list(frame, areas.list, state);
    render_description(frame, areas.description, state);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("COMMAND  ", Style::default().fg(Color::LightYellow)),
            Span::styled(
                state.command_preview(),
                Style::default().fg(Color::Rgb(255, 140, 220)),
            ),
        ])),
        areas.command,
    );
    render_input_line(frame, areas.input, state);
}

/// キー／マウスイベントをオプション画面の操作へ変換する。
pub fn handle_event(
    state: &mut OptionsState,
    event: crossterm::event::Event,
    area: Rect,
    buttons: &[Button; 3],
) -> Nav {
    match event {
        crossterm::event::Event::Key(key) if key.kind == KeyEventKind::Press => {
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('c'))
            {
                return Nav::Quit;
            }
            match (state.focus, key.code) {
                (_, KeyCode::Tab) => {
                    state.focus = match state.focus {
                        Focus::List => Focus::Input,
                        Focus::Input => Focus::List,
                    };
                    Nav::Stay
                }
                (Focus::List, KeyCode::Up | KeyCode::Char('k')) => {
                    state.move_selection(-1);
                    Nav::Stay
                }
                (Focus::List, KeyCode::Down | KeyCode::Char('j')) => {
                    state.move_selection(1);
                    Nav::Stay
                }
                (Focus::List, KeyCode::Enter) => {
                    state.insert_selected();
                    Nav::Stay
                }
                (Focus::List, KeyCode::Esc) => Nav::Back,
                (Focus::List, KeyCode::Char('q')) => Nav::Quit,
                (Focus::Input, KeyCode::Esc) => {
                    state.focus = Focus::List;
                    Nav::Stay
                }
                (Focus::Input, KeyCode::Enter) => {
                    state.commit_token();
                    Nav::Stay
                }
                (Focus::Input, KeyCode::Backspace) => {
                    state.backspace();
                    Nav::Stay
                }
                (Focus::Input, KeyCode::Left) => {
                    state.move_left();
                    Nav::Stay
                }
                (Focus::Input, KeyCode::Right) => {
                    state.move_right();
                    Nav::Stay
                }
                (Focus::Input, KeyCode::Char(ch)) => {
                    state.insert_char(ch);
                    Nav::Stay
                }
                _ => Nav::Stay,
            }
        }
        crossterm::event::Event::Mouse(mouse) => {
            let areas = options_areas(area);
            let position = ratatui::layout::Position::new(mouse.column, mouse.row);
            if mouse.kind == MouseEventKind::Down(crossterm::event::MouseButton::Left) {
                if areas.input.contains(position) {
                    state.focus = Focus::Input;
                    return Nav::Stay;
                }
                if areas.list.contains(position) && mouse.row >= areas.list.y {
                    let row = (mouse.row - areas.list.y) as usize;
                    if row < LIST_ROWS {
                        let index = state.scroll + row;
                        if index < state.entries.len() {
                            state.selected = index;
                        }
                        state.focus = Focus::List;
                        return Nav::Stay;
                    }
                }
            }
            event_to_nav(crossterm::event::Event::Mouse(mouse), buttons)
        }
        _ => Nav::Stay,
    }
}
