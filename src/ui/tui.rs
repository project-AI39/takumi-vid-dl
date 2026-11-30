use std::io::stdout;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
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
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};
use ratatui::{Frame, Terminal};
use tokio::sync::{mpsc, watch};

use crate::core::progress::ProgressState;

mod background;
mod logo;
mod options;
mod result;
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
pub fn advance_after_bootstrap(screen: Screen, state: &ProgressState, flow: f32) -> Screen {
    if screen == Screen::Logo && state.finished && flow >= 0.995 {
        Screen::Result
    } else {
        screen
    }
}

const BUTTON_WIDTH: u16 = 8;

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub label: &'static str,
    pub nav: Nav,
    pub area: Rect,
}

/// キャンバス下部の左右端に置く2ボタン。
pub fn footer_buttons(area: Rect) -> [Button; 2] {
    let row = area.y + area.height.saturating_sub(2);
    [
        Button {
            label: " Back ",
            nav: Nav::Back,
            area: Rect::new(area.x + 1, row, BUTTON_WIDTH, 1),
        },
        Button {
            label: " Next ",
            nav: Nav::Next,
            area: Rect::new(
                area.x + area.width.saturating_sub(BUTTON_WIDTH + 1),
                row,
                BUTTON_WIDTH,
                1,
            ),
        },
    ]
}

fn is_click(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left)
    )
}

/// 端末座標のマウスイベントをキャンバス座標へ変換する。
pub fn to_canvas_event(event: Event, canvas: Rect) -> Event {
    match event {
        Event::Mouse(mut mouse) => {
            mouse.column = mouse.column.saturating_sub(canvas.x);
            mouse.row = mouse.row.saturating_sub(canvas.y);
            Event::Mouse(mouse)
        }
        other => other,
    }
}

/// キーイベントと左クリックを同じ `Nav` へ変換する。
pub fn event_to_nav(event: Event, buttons: &[Button; 2]) -> Nav {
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

/// 暫定キャンバス寸法。オプションブラウザ実装後に確定する。
/// オプション画面の10行一覧・説明・コマンド・入力を収める寸法。
const CANVAS_WIDTH: u16 = 108;
const CANVAS_HEIGHT: u16 = 34;

pub(crate) fn canvas_rect(area: Rect) -> Rect {
    let width = CANVAS_WIDTH.min(area.width);
    let height = CANVAS_HEIGHT.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

fn inset(area: Rect, margin: u16) -> Rect {
    let horizontal = margin.min(area.width / 2);
    let vertical = margin.min(area.height / 2);
    Rect::new(
        area.x + horizontal,
        area.y + vertical,
        area.width.saturating_sub(horizontal * 2),
        area.height.saturating_sub(vertical * 2),
    )
}

pub(crate) fn footer_area(area: Rect) -> Rect {
    Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).split(area)[1]
}

fn centered_line(text: impl Into<String>, style: Style) -> Line<'static> {
    Span::styled(text.into(), style).into_centered_line()
}

fn screen_lines(screen: Screen) -> Vec<Line<'static>> {
    let dim = Style::default().fg(Color::DarkGray);
    vec![
        centered_line("（仮画面）", dim),
        Line::from(""),
        centered_line(screen.title(), Style::default().fg(Color::Gray)),
    ]
}

/// 下端の操作ボタンを描画する。結果画面と共通で使用する。
pub(crate) fn render_buttons(frame: &mut Frame, canvas: Rect) {
    render_buttons_active(frame, canvas, None);
}

/// アクティブなボタンだけ枠色を変えて描画する。
pub(crate) fn render_buttons_active(frame: &mut Frame, canvas: Rect, active: Option<Nav>) {
    let buttons = footer_buttons(footer_area(canvas));
    for button in &buttons {
        let style = if active == Some(button.nav) {
            Style::default()
                .fg(Color::Black)
                .bg(Color::LightMagenta)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White).bg(Color::Rgb(30, 34, 52))
        };
        frame.render_widget(
            Paragraph::new(centered_line(button.label, style)),
            button.area,
        );
    }
}

/// 1フレームを描画する。画面遷移と端末状態には依存しない純粋な描画処理。
pub fn render_frame(
    frame: &mut Frame,
    screen: Screen,
    state: &ProgressState,
    tick: usize,
    flow: f32,
    options: &options::OptionsState,
) {
    let area = frame.area();
    let canvas = canvas_rect(area);
    background::render_background(frame, area, tick);
    frame.render_widget(Clear, canvas);
    frame.render_widget(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .border_style(Style::default().fg(Color::White))
            .style(Style::default().bg(Color::Rgb(12, 14, 24)).fg(Color::White)),
        canvas,
    );

    // 背景は50msごと、既存の演出は100ms相当を保つため2フレームに1回進める。
    let animation_tick = tick / 2;
    if screen == Screen::Logo {
        logo::render_logo(frame, inset(canvas, 2), flow, animation_tick);
        return;
    }
    if screen == Screen::Result {
        result::render_result(frame, inset(canvas, 2), state, animation_tick, canvas);
        return;
    }
    if screen == Screen::Options {
        options::render_options(frame, inset(canvas, 2), options, canvas, animation_tick);
        return;
    }

    let content = Layout::vertical([Constraint::Min(0), Constraint::Length(3)]).split(canvas)[0];
    let body = Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).split(content);
    frame.render_widget(
        Paragraph::new(centered_line(
            screen.title(),
            Style::default()
                .fg(Color::LightYellow)
                .add_modifier(Modifier::BOLD),
        )),
        body[0],
    );
    frame.render_widget(Paragraph::new(screen_lines(screen)), body[1]);
    render_buttons(frame, canvas);
}

/// フル画面 UI のメインループ。bootstrap 状態を監視しながら入力を待つ。
pub async fn run(rx: watch::Receiver<ProgressState>, ytdlp_path: PathBuf) -> Result<()> {
    let _guard = Guard::<CrosstermMode>::new()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut screen = Screen::Logo;
    let mut tick = 0usize;
    let mut flow = 0.0f32;
    let mut options = options::OptionsState::default();
    let mut interval = tokio::time::interval(Duration::from_millis(50));

    // 入力待機は1つのブロッキングタスクに集約する。ループごとに作り直すと
    // キャンセルできない待機タスクがイベントを横取りして取りこぼす。
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<Event>();
    let running = Arc::new(AtomicBool::new(true));
    let input_running = running.clone();
    let input_task = tokio::task::spawn_blocking(move || {
        while input_running.load(Ordering::Relaxed) {
            match event::poll(Duration::from_millis(50)) {
                Ok(true) => match event::read() {
                    Ok(event) => {
                        if event_tx.send(event).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                },
                Ok(false) => {}
                Err(_) => break,
            }
        }
    });

    loop {
        let state = rx.borrow();
        let target = state.resolved() as f32 / state.stages.len().max(1) as f32;
        drop(state);
        if flow < target {
            flow = (flow + 0.02).min(target);
        }
        if screen == Screen::Options && !options.help_loaded {
            let path = ytdlp_path.clone();
            if let Ok(Ok(text)) =
                tokio::task::spawn_blocking(move || options::fetch_help(&path)).await
            {
                options.entries = options::parse_help(&text);
            }
            options.help_loaded = true;
        }
        terminal.draw(|frame| {
            render_frame(frame, screen, &rx.borrow(), tick, flow, &options);
        })?;

        let area = terminal.get_frame().area();
        let canvas = canvas_rect(area);
        let buttons = footer_buttons(footer_area(canvas));

        tokio::select! {
            _ = interval.tick() => {
                tick = tick.saturating_add(1);
            }
            received = event_rx.recv() => {
                if let Some(mut event) = received {
                    // キーのリピートは最新1件だけを反映するが、クリックの Down は
                    // 直後の Up に上書きすると当たり判定が失われるので優先して残す。
                    let mut has_click = is_click(&event);
                    while let Ok(next) = event_rx.try_recv() {
                        if is_click(&next) {
                            event = next;
                            has_click = true;
                        } else if !has_click {
                            event = next;
                        }
                    }
                    let event = to_canvas_event(event, canvas);
                    let nav = if screen == Screen::Options {
                        options::handle_event(&mut options, event)
                    } else {
                        event_to_nav(event, &buttons)
                    };
                    match navigate(screen, nav) {
                        Some(next) => screen = next,
                        None => break,
                    }
                }
            }
        }

        screen = advance_after_bootstrap(screen, &rx.borrow(), flow);
    }
    running.store(false, Ordering::Relaxed);
    let _ = input_task.await;
    Ok(())
}
