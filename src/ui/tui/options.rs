use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::Frame;

use super::{render_buttons_active, Button, Nav};

#[cfg(test)]
mod tests;

pub const LIST_ROWS: usize = 10;
const COMMAND_ROWS: u16 = 7;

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
    Description,
    Command,
    Back,
    Next,
}

impl Focus {
    fn next(self) -> Self {
        match self {
            Self::List => Self::Description,
            Self::Description => Self::Command,
            Self::Command => Self::Back,
            Self::Back => Self::Next,
            Self::Next => Self::List,
        }
    }
}

#[derive(Clone, Debug)]
pub struct OptionsState {
    pub entries: Vec<OptionEntry>,
    pub selected: usize,
    pub scroll: usize,
    pub description_scroll: usize,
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
            description_scroll: 0,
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

    pub fn scroll_description(&mut self, delta: isize, visible: usize) {
        let count = self
            .entries
            .get(self.selected)
            .map(|entry| entry.description.len() + 4)
            .unwrap_or(0);
        let max = count.saturating_sub(visible);
        self.description_scroll = (self.description_scroll as isize + delta)
            .clamp(0, max as isize)
            .max(0) as usize;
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
            chars.splice(start..end.min(chars.len()), vec![ch]);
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
}

#[derive(Clone, Copy)]
pub struct OptionsAreas {
    pub list: Rect,
    pub description: Rect,
    pub command: Rect,
}

/// キャンバス内の領域を計算する。描画とマウス判定で共通使用する。
pub fn options_areas(area: Rect) -> OptionsAreas {
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(COMMAND_ROWS),
    ])
    .split(area);
    let gap = 1u16;
    let left = (area.width.saturating_sub(gap)) / 2;
    let columns = Layout::horizontal([
        Constraint::Length(left),
        Constraint::Length(gap),
        Constraint::Min(0),
    ])
    .split(rows[1]);
    OptionsAreas {
        list: columns[0],
        description: columns[2],
        command: rows[2],
    }
}

/// 内側の要素は単線。アクティブだけマゼンタにする。
fn framed(frame: &mut Frame, area: Rect, active: bool) -> Rect {
    let style = if active {
        Style::default().fg(Color::LightMagenta)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(style);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    inner
}

fn render_scrollbar(frame: &mut Frame, area: Rect, position: usize, total: usize) {
    if total == 0 || area.height == 0 {
        return;
    }
    let track = area.height as usize;
    let thumb = (position * track / total).min(track.saturating_sub(1));
    for row in 0..track {
        let symbol = if row == thumb { "█" } else { "│" };
        frame.render_widget(
            Paragraph::new(Span::styled(symbol, Style::default().fg(Color::DarkGray))),
            Rect::new(area.x, area.y + row as u16, 1, 1),
        );
    }
}

fn render_list(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let inner = framed(frame, area, state.focus == Focus::List);
    let columns = Layout::horizontal([Constraint::Min(0), Constraint::Length(1)]).split(inner);
    for row in 0..LIST_ROWS {
        let index = state.scroll + row;
        if index >= state.entries.len() {
            break;
        }
        let entry = &state.entries[index];
        let label = entry.label();
        let text: String = label
            .chars()
            .take(columns[0].width.saturating_sub(4) as usize)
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
            Rect::new(columns[0].x, columns[0].y + row as u16, columns[0].width, 1),
        );
    }
    render_scrollbar(frame, columns[1], state.scroll, state.entries.len());
}

fn render_description(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let inner = framed(frame, area, state.focus == Focus::Description);
    let columns = Layout::horizontal([Constraint::Min(0), Constraint::Length(1)]).split(inner);
    let entry = state.entries.get(state.selected);
    let lines: Vec<Line<'static>> = match entry {
        Some(entry) => {
            let mut lines = vec![
                Span::styled(
                    entry.label(),
                    Style::default()
                        .fg(Color::LightYellow)
                        .add_modifier(Modifier::BOLD),
                )
                .into_centered_line(),
                Span::styled(entry.section.clone(), Style::default().fg(Color::Gray))
                    .into_centered_line(),
                Line::from(""),
            ];
            if let Some(short) = &entry.short {
                lines.push(
                    Span::styled(
                        format!("alias: {short}"),
                        Style::default().fg(Color::DarkGray),
                    )
                    .into_centered_line(),
                );
            }
            for text in &entry.description {
                lines.push(
                    Span::styled(text.clone(), Style::default().fg(Color::White))
                        .into_centered_line(),
                );
            }
            lines
        }
        None => vec![
            Line::from("").centered(),
            Line::from(Span::styled(
                "No options available",
                Style::default().fg(Color::Gray),
            ))
            .centered(),
        ],
    };
    let visible = columns[0].height as usize;
    for row in 0..visible.min(lines.len().saturating_sub(state.description_scroll)) {
        let line = lines[state.description_scroll + row].clone();
        frame.render_widget(
            Paragraph::new(line),
            Rect::new(columns[0].x, columns[0].y + row as u16, columns[0].width, 1),
        );
    }
    render_scrollbar(frame, columns[1], state.description_scroll, lines.len());
}

fn command_lines(state: &OptionsState, width: usize) -> Vec<String> {
    let input = format!("yt-dlp {}", state.input.trim());
    crate::ui::wrap_text(&input, width.max(1))
}

fn render_command(frame: &mut Frame, area: Rect, state: &OptionsState) {
    let inner = framed(frame, area, state.focus == Focus::Command);
    let width = inner.width as usize;
    let lines = command_lines(state, width);
    let chars = state.chars();
    let mut consumed = 0usize;
    for (row, text) in lines.iter().enumerate() {
        if row >= inner.height as usize {
            break;
        }
        let mut spans = Vec::new();
        for ch in text.chars() {
            let index = consumed;
            consumed += 1;
            let selected = state
                .selection
                .map(|(start, end)| {
                    index >= start + "yt-dlp ".len() && index < end + "yt-dlp ".len()
                })
                .unwrap_or(false);
            let cursor = state.focus == Focus::Command && index == state.cursor + "yt-dlp ".len();
            let style = if selected || cursor {
                Style::default().fg(Color::Black).bg(Color::LightMagenta)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        let _ = &chars;
        frame.render_widget(
            Paragraph::new(Line::from(spans)),
            Rect::new(inner.x, inner.y + row as u16, inner.width, 1),
        );
    }
}

/// オプション画面を描画する。
pub fn render_options(frame: &mut Frame, area: Rect, state: &OptionsState, canvas: Rect) {
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(COMMAND_ROWS),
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
    render_command(frame, areas.command, state);
    let active = match state.focus {
        Focus::Back => Some(Nav::Back),
        Focus::Next => Some(Nav::Next),
        _ => None,
    };
    render_buttons_active(frame, canvas, active);
}

fn set_command_cursor(state: &mut OptionsState, area: Rect, column: u16, row: u16) {
    let inner = framed_dummy(area);
    if row < inner.y || row >= inner.y + inner.height {
        return;
    }
    let width = inner.width as usize;
    let lines = command_lines(state, width);
    let line_index = (row - inner.y) as usize;
    if line_index >= lines.len() {
        return;
    }
    let mut index = lines[..line_index]
        .iter()
        .map(|line| line.chars().count())
        .sum::<usize>();
    index = index.saturating_add((column.saturating_sub(inner.x)) as usize);
    state.cursor = index
        .saturating_sub("yt-dlp ".len())
        .min(state.chars().len());
}

fn framed_dummy(area: Rect) -> Rect {
    Rect::new(
        area.x + 1,
        area.y + 1,
        area.width.saturating_sub(2),
        area.height.saturating_sub(2),
    )
}

/// キー／マウスイベントをオプション画面の操作へ変換する。
pub fn handle_event(
    state: &mut OptionsState,
    event: crossterm::event::Event,
    area: Rect,
    buttons: &[Button; 2],
) -> Nav {
    match event {
        crossterm::event::Event::Key(key) if key.kind == KeyEventKind::Press => {
            if key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('c'))
            {
                return Nav::Quit;
            }
            if key.code == KeyCode::Tab {
                state.focus = state.focus.next();
                return Nav::Stay;
            }
            match state.focus {
                Focus::List => match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        state.move_selection(-1);
                        Nav::Stay
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        state.move_selection(1);
                        Nav::Stay
                    }
                    KeyCode::Enter => {
                        state.insert_selected();
                        Nav::Stay
                    }
                    KeyCode::Esc => Nav::Back,
                    KeyCode::Char('q') => Nav::Quit,
                    _ => Nav::Stay,
                },
                Focus::Description => match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        state.scroll_description(-1, 8);
                        Nav::Stay
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        state.scroll_description(1, 8);
                        Nav::Stay
                    }
                    KeyCode::Esc => Nav::Back,
                    KeyCode::Char('q') => Nav::Quit,
                    _ => Nav::Stay,
                },
                Focus::Command => match key.code {
                    KeyCode::Backspace => {
                        state.backspace();
                        Nav::Stay
                    }
                    KeyCode::Left => {
                        state.move_left();
                        Nav::Stay
                    }
                    KeyCode::Right => {
                        state.move_right();
                        Nav::Stay
                    }
                    KeyCode::Enter => {
                        state.commit_token();
                        Nav::Stay
                    }
                    KeyCode::Esc => Nav::Back,
                    KeyCode::Char(ch) => {
                        state.insert_char(ch);
                        Nav::Stay
                    }
                    _ => Nav::Stay,
                },
                Focus::Back => match key.code {
                    KeyCode::Enter => Nav::Back,
                    KeyCode::Esc => Nav::Back,
                    _ => Nav::Stay,
                },
                Focus::Next => match key.code {
                    KeyCode::Enter => Nav::Next,
                    KeyCode::Esc => Nav::Back,
                    _ => Nav::Stay,
                },
            }
        }
        crossterm::event::Event::Mouse(mouse)
            if mouse.kind == MouseEventKind::Down(MouseButton::Left) =>
        {
            let areas = options_areas(area);
            let position = Position::new(mouse.column, mouse.row);
            for button in buttons {
                if button.area.contains(position) {
                    state.focus = if button.nav == Nav::Back {
                        Focus::Back
                    } else {
                        Focus::Next
                    };
                    return Nav::Stay;
                }
            }
            if areas.list.contains(position) {
                state.focus = Focus::List;
                let inner = framed_dummy(areas.list);
                if mouse.column == inner.right() {
                    let total = state.entries.len().max(1);
                    let track = inner.height.max(1) as usize;
                    let target = ((mouse.row - inner.y) as usize * total) / track;
                    state.scroll = target.min(state.entries.len().saturating_sub(LIST_ROWS));
                } else if mouse.row >= inner.y {
                    let row = (mouse.row - inner.y) as usize;
                    if row < LIST_ROWS {
                        let index = state.scroll + row;
                        if index < state.entries.len() {
                            state.selected = index;
                        }
                    }
                }
                return Nav::Stay;
            }
            if areas.description.contains(position) {
                state.focus = Focus::Description;
                let inner = framed_dummy(areas.description);
                if mouse.column == inner.right() {
                    let total = state
                        .entries
                        .get(state.selected)
                        .map(|entry| entry.description.len() + 4)
                        .unwrap_or(1)
                        .max(1);
                    let track = inner.height.max(1) as usize;
                    let target = ((mouse.row - inner.y) as usize * total) / track;
                    state.description_scroll = target.min(total.saturating_sub(track));
                }
                return Nav::Stay;
            }
            if areas.command.contains(position) {
                state.focus = Focus::Command;
                set_command_cursor(state, areas.command, mouse.column, mouse.row);
                return Nav::Stay;
            }
            Nav::Stay
        }
        _ => Nav::Stay,
    }
}
