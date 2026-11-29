use std::io::stdout;
use std::marker::PhantomData;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
    MouseButton, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use ratatui::{Frame, Terminal};
use tokio::sync::watch;

use crate::core::progress::{ProgressState, StageStatus};

#[cfg(test)]
mod tests;

/// フル画面 UI の画面集合。定義順がそのまま進行順になる。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Screen {
    Logo,
    Result,
    Options,
    OutputDirectory,
    Urls,
    Run,
}

impl Screen {
    pub const ALL: [Screen; 6] = [
        Self::Logo,
        Self::Result,
        Self::Options,
        Self::OutputDirectory,
        Self::Urls,
        Self::Run,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Logo => "LOGO",
            Self::Result => "RESULT",
            Self::Options => "OPTIONS",
            Self::OutputDirectory => "OUTPUT DIRECTORY",
            Self::Urls => "URLs",
            Self::Run => "RUN",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|screen| *screen == self).unwrap()
    }
}

/// キーとマウスを正規化した画面操作。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Nav {
    Next,
    Back,
    Quit,
    Stay,
}

/// 定義順の遷移。先頭・末尾では画面を動かさず、`Quit` だけループを終える。
pub fn navigate(screen: Screen, nav: Nav) -> Option<Screen> {
    match nav {
        Nav::Stay => Some(screen),
        Nav::Quit => None,
        Nav::Next => Screen::ALL
            .get(screen.index() + 1)
            .copied()
            .or(Some(screen)),
        Nav::Back => {
            if screen.index() == 0 {
                Some(screen)
            } else {
                Screen::ALL.get(screen.index() - 1).copied()
            }
        }
    }
}

/// bootstrap が終わったらロゴから結果画面へ自動で進める。
pub fn advance_after_bootstrap(screen: Screen, state: &ProgressState) -> Screen {
    if screen == Screen::Logo && state.finished {
        Screen::Result
    } else {
        screen
    }
}

const BUTTON_WIDTH: u16 = 18;

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub label: &'static str,
    pub nav: Nav,
    pub area: Rect,
}

/// フッターの3ボタン。キー操作と同じ領域をマウス判定にも使う。
pub fn footer_buttons(area: Rect) -> [Button; 3] {
    let labels = ["[ Enter 次へ ]", "[ Esc 戻る ]", "[ q 終了 ]"];
    let navs = [Nav::Next, Nav::Back, Nav::Quit];
    let total = BUTTON_WIDTH * 3 + 2;
    let start = area.x + area.width.saturating_sub(total) / 2;
    let row = area.y + area.height.saturating_sub(2);
    std::array::from_fn(|index| Button {
        label: labels[index],
        nav: navs[index],
        area: Rect::new(
            start + (BUTTON_WIDTH + 1) * index as u16,
            row,
            BUTTON_WIDTH,
            1,
        ),
    })
}

/// キーイベントと左クリックを同じ `Nav` へ変換する。
pub fn event_to_nav(event: Event, buttons: &[Button; 3]) -> Nav {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
            KeyCode::Enter => Nav::Next,
            KeyCode::Esc => Nav::Back,
            KeyCode::Char('q') => Nav::Quit,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Nav::Quit,
            _ => Nav::Stay,
        },
        Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => buttons
            .iter()
            .find(|button| button.area.contains(Position::new(mouse.column, mouse.row)))
            .map(|button| button.nav)
            .unwrap_or(Nav::Stay),
        _ => Nav::Stay,
    }
}

/// 端末モードの enter / exit を差し替え可能にするための境界。
pub trait TerminalMode {
    fn enter() -> Result<()>;
    fn exit();
}

pub struct CrosstermMode;

impl TerminalMode for CrosstermMode {
    fn enter() -> Result<()> {
        enable_raw_mode()?;
        if let Err(error) = execute!(stdout(), EnterAlternateScreen, EnableMouseCapture) {
            let _ = disable_raw_mode();
            return Err(error.into());
        }
        Ok(())
    }

    fn exit() {
        let _ = execute!(stdout(), DisableMouseCapture, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

/// RAII で端末モードを管理する。正常・エラー・パニックのどの経路でも `exit` を呼ぶ。
pub struct Guard<T: TerminalMode> {
    _marker: PhantomData<T>,
}

impl<T: TerminalMode> Guard<T> {
    pub fn new() -> Result<Self> {
        T::enter()?;
        Ok(Self {
            _marker: PhantomData,
        })
    }
}

impl<T: TerminalMode> Drop for Guard<T> {
    fn drop(&mut self) {
        T::exit();
    }
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = area.width.min(width).max(3);
    let height = area.height.min(height).max(3);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

fn footer_area(area: Rect) -> Rect {
    Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).split(area)[1]
}

fn stage_meter(state: &ProgressState) -> String {
    let total = state.stages.len();
    let done = state.resolved();
    let mut meter = String::new();
    for index in 0..total {
        meter.push(if index < done { '▰' } else { '▱' });
    }
    format!("{meter}  {done}/{total} stages")
}

fn current_stage(state: &ProgressState) -> &'static str {
    for (stage, status) in &state.stages {
        if *status == StageStatus::Running {
            return stage.label();
        }
    }
    if state.finished {
        "complete"
    } else {
        "preparing"
    }
}

fn centered_line(text: impl Into<String>, style: Style) -> Line<'static> {
    Span::styled(text.into(), style).into_centered_line()
}

fn screen_lines(screen: Screen, state: &ProgressState, tick: usize) -> Vec<Line<'static>> {
    let dim = Style::default().fg(Color::DarkGray);
    match screen {
        Screen::Logo => {
            let spinner = crate::ui::render::SPINNER[tick % crate::ui::render::SPINNER.len()];
            vec![
                centered_line(
                    "TAKUMI VIDEO DOWNLOADER",
                    Style::default()
                        .fg(Color::LightMagenta)
                        .add_modifier(Modifier::BOLD),
                ),
                centered_line("匠 video downloader", Style::default().fg(Color::Gray)),
                Line::from(""),
                centered_line(stage_meter(state), Style::default().fg(Color::LightGreen)),
                centered_line(
                    format!("{spinner}  {}", current_stage(state)),
                    Style::default().fg(Color::LightYellow),
                ),
            ]
        }
        Screen::Result => {
            let mut lines = vec![centered_line("（仮画面）", dim), Line::from("")];
            if let Some(error) = &state.error {
                lines.push(centered_line(
                    error.clone(),
                    Style::default().fg(Color::LightRed),
                ));
            }
            lines
        }
        _ => vec![
            centered_line("（仮画面）", dim),
            Line::from(""),
            centered_line(screen.title(), Style::default().fg(Color::Gray)),
        ],
    }
}

/// 1フレームを描画する。画面遷移と端末状態には依存しない純粋な描画処理。
pub fn render_frame(frame: &mut Frame, screen: Screen, state: &ProgressState, tick: usize) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(Color::Rgb(12, 14, 24)).fg(Color::White)),
        area,
    );

    let content = centered(area, 96, 20);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::White))
        .title(centered_line(
            screen.title(),
            Style::default()
                .fg(Color::LightYellow)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(content);
    frame.render_widget(block, content);
    frame.render_widget(Paragraph::new(screen_lines(screen, state, tick)), inner);

    let buttons = footer_buttons(footer_area(area));
    for button in &buttons {
        frame.render_widget(
            Paragraph::new(centered_line(
                button.label,
                Style::default().fg(Color::Black).bg(Color::LightMagenta),
            )),
            button.area,
        );
    }
}

/// フル画面 UI のメインループ。bootstrap 状態を監視しながら入力を待つ。
pub async fn run(rx: watch::Receiver<ProgressState>) -> Result<()> {
    let _guard = Guard::<CrosstermMode>::new()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut screen = Screen::Logo;
    let mut tick = 0usize;
    let mut interval = tokio::time::interval(Duration::from_millis(100));

    loop {
        terminal.draw(|frame| {
            render_frame(frame, screen, &rx.borrow(), tick);
        })?;

        let area = terminal.get_frame().area();
        let buttons = footer_buttons(footer_area(area));
        let input = tokio::task::spawn_blocking(|| -> Result<Option<Event>> {
            if event::poll(Duration::from_millis(80))? {
                Ok(Some(event::read()?))
            } else {
                Ok(None)
            }
        });

        tokio::select! {
            _ = interval.tick() => {
                tick = tick.saturating_add(1);
            }
            joined = input => {
                if let Ok(Ok(Some(event))) = joined {
                    let nav = event_to_nav(event, &buttons);
                    match navigate(screen, nav) {
                        Some(next) => screen = next,
                        None => break,
                    }
                }
            }
        }

        screen = advance_after_bootstrap(screen, &rx.borrow());
    }
    Ok(())
}
