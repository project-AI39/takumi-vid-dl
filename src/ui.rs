use std::collections::HashMap;
use std::future::Future;
use std::io::{stdout, IsTerminal};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use crossterm::terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, Paragraph};
use ratatui::{Frame, Terminal};
use tokio::sync::mpsc;

use crate::http::Progress;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Stage {
    Preflight,
    PlatformDetect,
    Runtime,
    Ytdlp,
    Versions,
}

impl Stage {
    pub fn label(self) -> &'static str {
        match self {
            Stage::Preflight => "Preflight",
            Stage::PlatformDetect => "OS detection",
            Stage::Runtime => "Runtime",
            Stage::Ytdlp => "yt-dlp",
            Stage::Versions => "Versions",
        }
    }

    pub fn all() -> [Stage; 5] {
        [
            Stage::Preflight,
            Stage::PlatformDetect,
            Stage::Runtime,
            Stage::Ytdlp,
            Stage::Versions,
        ]
    }
}

#[derive(Clone, Debug)]
pub enum StageStatus {
    Pending,
    Running,
    Success,
    Failed(String),
}

impl StageStatus {
    pub fn label(&self) -> String {
        match self {
            StageStatus::Pending => "pending".to_string(),
            StageStatus::Running => "running".to_string(),
            StageStatus::Success => "ok".to_string(),
            StageStatus::Failed(message) => format!("failed: {message}"),
        }
    }

    fn color(&self) -> Color {
        match self {
            StageStatus::Pending => Color::Gray,
            StageStatus::Running => Color::Yellow,
            StageStatus::Success => Color::Green,
            StageStatus::Failed(_) => Color::Red,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Stage(Stage, StageStatus),
    Progress(Progress),
    Log(String),
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub stages: HashMap<Stage, StageStatus>,
    pub progress: Option<Progress>,
    pub log: String,
}

pub struct TerminalGuard {
    active: Arc<AtomicBool>,
    real: bool,
}

impl TerminalGuard {
    pub fn new() -> Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self {
            active: Arc::new(AtomicBool::new(true)),
            real: true,
        })
    }

    pub fn for_test(active: Arc<AtomicBool>) -> Self {
        active.store(true, Ordering::SeqCst);
        Self {
            active,
            real: false,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active.load(Ordering::SeqCst)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if self.real {
            let _ = crossterm::terminal::disable_raw_mode();
        }
        self.active.store(false, Ordering::SeqCst);
    }
}

pub fn render(frame: &mut Frame, snapshot: &Snapshot) {
    let chunks = Layout::vertical([
        Constraint::Length(8),
        Constraint::Length(3),
        Constraint::Length(3),
    ])
    .split(frame.area());

    let stage_lines: Vec<Line> = Stage::all()
        .iter()
        .map(|stage| {
            let status = snapshot
                .stages
                .get(stage)
                .cloned()
                .unwrap_or(StageStatus::Pending);
            Line::from(vec![
                Span::styled(
                    format!("{:<14}", stage.label()),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(status.label(), Style::default().fg(status.color())),
            ])
        })
        .collect();
    frame.render_widget(
        Paragraph::new(stage_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" takumi-vid-dl bootstrap "),
        ),
        chunks[0],
    );

    let (label, ratio) = match &snapshot.progress {
        Some(progress) => {
            let ratio = match progress.total {
                Some(total) if total > 0 => (progress.received as f64 / total as f64).min(1.0),
                _ => 0.0,
            };
            (format!("{}: {}", progress.label, progress.received), ratio)
        }
        None => ("waiting".to_string(), 0.0),
    };
    frame.render_widget(
        Gauge::default()
            .block(Block::default().borders(Borders::ALL).title(" progress "))
            .gauge_style(Style::default().fg(Color::Cyan))
            .ratio(ratio)
            .label(label),
        chunks[1],
    );

    frame.render_widget(
        Paragraph::new(snapshot.log.clone())
            .block(Block::default().borders(Borders::ALL).title(" status ")),
        chunks[2],
    );
}

fn apply_event(snapshot: &mut Snapshot, event: Event) {
    match event {
        Event::Stage(stage, status) => {
            snapshot.stages.insert(stage, status);
        }
        Event::Progress(progress) => {
            snapshot.progress = Some(progress);
        }
        Event::Log(message) => {
            snapshot.log = message;
        }
    }
}

pub async fn run<T>(rx: &mut mpsc::Receiver<Event>, task: T) -> Result<Vec<String>>
where
    T: Future<Output = Result<Vec<String>>>,
{
    tokio::pin!(task);

    if !stdout().is_terminal() {
        let mut events_open = true;
        loop {
            if events_open {
                tokio::select! {
                    event = rx.recv() => {
                        match event {
                            Some(event) => {
                                let mut snapshot = Snapshot::default();
                                apply_event(&mut snapshot, event);
                            }
                            None => events_open = false,
                        }
                    }
                    result = &mut task => return result,
                }
            } else {
                return task.await;
            }
        }
    }

    let _guard = TerminalGuard::new()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut snapshot = Snapshot::default();
    let mut ticker = tokio::time::interval(Duration::from_millis(100));
    let mut events_open = true;

    loop {
        if events_open {
            tokio::select! {
                event = rx.recv() => {
                    match event {
                        Some(event) => apply_event(&mut snapshot, event),
                        None => events_open = false,
                    }
                }
                _ = ticker.tick() => {
                    terminal.draw(|frame| render(frame, &snapshot))?;
                }
                result = &mut task => {
                    terminal.draw(|frame| render(frame, &snapshot))?;
                    return result;
                }
            }
        } else {
            tokio::select! {
                _ = ticker.tick() => {
                    terminal.draw(|frame| render(frame, &snapshot))?;
                }
                result = &mut task => {
                    terminal.draw(|frame| render(frame, &snapshot))?;
                    return result;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    #[test]
    fn terminal_guard_restores_on_normal_drop() {
        let active = Arc::new(AtomicBool::new(false));
        {
            let guard = TerminalGuard::for_test(active.clone());
            assert!(guard.is_active());
        }
        assert!(!active.load(Ordering::SeqCst));
    }

    #[test]
    fn terminal_guard_restores_on_panic_path() {
        let active = Arc::new(AtomicBool::new(false));
        let result = std::panic::catch_unwind(|| {
            let guard = TerminalGuard::for_test(active.clone());
            assert!(guard.is_active());
            panic!("simulated failure");
        });
        assert!(result.is_err());
        assert!(!active.load(Ordering::SeqCst));
    }

    #[tokio::test]
    async fn ui_applies_progress_event() {
        let mut snapshot = Snapshot::default();
        apply_event(
            &mut snapshot,
            Event::Progress(Progress {
                label: "runtime".into(),
                received: 42,
                total: Some(100),
            }),
        );
        assert_eq!(snapshot.progress.unwrap().received, 42);
    }

    #[tokio::test]
    async fn ui_run_returns_task_result_without_tty() {
        let (_tx, mut rx) = mpsc::channel(4);
        let lines = run(&mut rx, async { Ok(vec!["done".to_string()]) })
            .await
            .unwrap();
        assert_eq!(lines, vec!["done"]);
    }

    #[test]
    fn ui_renders_stages_and_progress() {
        let backend = TestBackend::new(80, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut snapshot = Snapshot::default();
        snapshot
            .stages
            .insert(Stage::PlatformDetect, StageStatus::Running);
        snapshot.stages.insert(Stage::Runtime, StageStatus::Success);
        snapshot.progress = Some(Progress {
            label: "runtime".into(),
            received: 50,
            total: Some(100),
        });
        snapshot.log = "checking assets".into();

        terminal.draw(|frame| render(frame, &snapshot)).unwrap();
        let buffer = terminal.backend().buffer();
        let text = buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(text.contains("OS detection"));
        assert!(text.contains("Runtime"));
        assert!(text.contains("runtime: 50"));
        assert!(text.contains("checking assets"));
    }
}
