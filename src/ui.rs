use std::future::Future;
use std::io::{stdout, IsTerminal, Write};

use anyhow::Result;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TryRecvError;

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
}

#[derive(Clone, Debug)]
pub enum Event {
    Stage(Stage, StageStatus),
    Progress(Progress),
    Log(String),
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub stage: Option<(Stage, StageStatus)>,
    pub progress: Option<Progress>,
    pub log: Option<String>,
}

pub struct LineProgress<W: Write> {
    writer: W,
    last_width: usize,
}

impl<W: Write> LineProgress<W> {
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            last_width: 0,
        }
    }

    pub fn write_status(&mut self, text: &str) -> Result<()> {
        writeln!(self.writer, "{text}")?;
        self.writer.flush()?;
        Ok(())
    }

    pub fn write_line(&mut self, text: &str) -> Result<()> {
        let width = text.chars().count();
        let padding = self.last_width.saturating_sub(width);
        write!(self.writer, "\r{}{}\r", text, " ".repeat(padding))?;
        self.writer.flush()?;
        self.last_width = width;
        Ok(())
    }

    pub fn clear(&mut self) -> Result<()> {
        if self.last_width > 0 {
            write!(self.writer, "\r{}\r", " ".repeat(self.last_width))?;
            self.writer.flush()?;
            self.last_width = 0;
        }
        Ok(())
    }

    pub fn finish(&mut self, lines: &[String]) -> Result<()> {
        if self.last_width > 0 {
            write!(self.writer, "\r{}\r\n", " ".repeat(self.last_width))?;
        }
        for line in lines {
            writeln!(self.writer, "{line}")?;
        }
        self.writer.flush()?;
        self.last_width = 0;
        Ok(())
    }
}

fn status_line(snapshot: &Snapshot) -> String {
    let status = match &snapshot.stage {
        Some((stage, status)) => format!("{}: {}", stage.label(), status.label()),
        None => "Bootstrapping".to_string(),
    };
    match &snapshot.log {
        Some(log) if !log.is_empty() => format!("{status} - {log}"),
        _ => status,
    }
}

fn progress_line(snapshot: &Snapshot) -> Option<String> {
    let progress = snapshot.progress.as_ref()?;
    match progress.total {
        Some(total) if total > 0 => {
            let percent = ((progress.received as f64 / total as f64) * 100.0).floor() as u64;
            let percent = percent.min(100);
            let filled = (percent / 10) as usize;
            Some(format!(
                "{} [{}{}] {}%",
                progress.label,
                "#".repeat(filled),
                "-".repeat(10 - filled),
                percent
            ))
        }
        _ => Some(format!(
            "{} [----------] {} MB",
            progress.label,
            progress.received / (1024 * 1024)
        )),
    }
}

fn apply_event(snapshot: &mut Snapshot, event: Event) {
    match event {
        Event::Stage(stage, status) => snapshot.stage = Some((stage, status)),
        Event::Progress(progress) => snapshot.progress = Some(progress),
        Event::Log(message) => snapshot.log = Some(message),
    }
}

fn drain_events(rx: &mut mpsc::Receiver<Event>, snapshot: &mut Snapshot) -> bool {
    loop {
        match rx.try_recv() {
            Ok(event) => apply_event(snapshot, event),
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

fn render_current<W: Write>(
    ui: &mut LineProgress<W>,
    snapshot: &Snapshot,
    last_status: &mut Option<String>,
    last_progress: &mut Option<String>,
) -> Result<()> {
    let status = status_line(snapshot);
    if last_status.as_deref() != Some(status.as_str()) {
        ui.write_status(&status)?;
        *last_status = Some(status);
    }

    let progress = progress_line(snapshot);
    if last_progress != &progress {
        match &progress {
            Some(text) => ui.write_line(text)?,
            None => ui.clear()?,
        }
        *last_progress = progress;
    }
    Ok(())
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
                        if event.is_none() {
                            events_open = false;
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

    let mut ui = LineProgress::new(stdout());
    let mut snapshot = Snapshot::default();
    let mut last_status = Some(status_line(&snapshot));
    let mut last_progress: Option<String> = None;
    let mut events_open;

    loop {
        events_open = drain_events(rx, &mut snapshot);
        render_current(&mut ui, &snapshot, &mut last_status, &mut last_progress)?;

        if events_open {
            tokio::select! {
                event = rx.recv() => {
                    let _ = event;
                }
                result = &mut task => {
                    let _ = drain_events(rx, &mut snapshot);
                    render_current(&mut ui, &snapshot, &mut last_status, &mut last_progress)?;
                    let completed = result;
                    let lines = completed.as_ref().cloned().unwrap_or_default();
                    ui.finish(&lines)?;
                    return completed;
                }
            }
        } else {
            let completed = task.await;
            let lines = completed.as_ref().cloned().unwrap_or_default();
            ui.finish(&lines)?;
            return completed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_line_includes_failure_reason() {
        let snapshot = Snapshot {
            stage: Some((Stage::Ytdlp, StageStatus::Failed("asset not found".into()))),
            progress: None,
            log: None,
        };
        assert_eq!(status_line(&snapshot), "yt-dlp: failed: asset not found");
    }

    #[test]
    fn progress_line_uses_text_bar_and_integer_percent() {
        let snapshot = Snapshot {
            stage: None,
            progress: Some(Progress {
                label: "runtime".into(),
                received: 500,
                total: Some(1000),
                done: false,
            }),
            log: None,
        };
        assert_eq!(
            progress_line(&snapshot).unwrap(),
            "runtime [#####-----] 50%"
        );

        let snapshot = Snapshot {
            progress: Some(Progress {
                label: "runtime".into(),
                received: 501,
                total: Some(1000),
                done: false,
            }),
            ..Snapshot::default()
        };
        assert_eq!(
            progress_line(&snapshot).unwrap(),
            "runtime [#####-----] 50%"
        );
    }

    #[test]
    fn line_progress_writes_carriage_return_and_clears() {
        let mut buffer = Vec::new();
        {
            let mut ui = LineProgress::new(&mut buffer);
            ui.write_line("short").unwrap();
            ui.write_line("[#####-----] 50%").unwrap();
            ui.clear().unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("\rshort\r"));
        assert!(output.contains("\r[#####-----] 50%\r"));
        assert!(output.ends_with('\r'));
        let cleared = output.rsplit('\r').nth(1).unwrap_or("");
        assert_eq!(cleared.len(), "[#####-----] 50%".len());
        assert!(cleared.chars().all(|c| c == ' '));
        assert!(!output.contains('\u{1b}'));
    }

    #[test]
    fn line_progress_pads_shorter_lines() {
        let mut buffer = Vec::new();
        {
            let mut ui = LineProgress::new(&mut buffer);
            ui.write_line("a much longer progress line").unwrap();
            ui.write_line("short").unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        let expected = format!("\rshort{}\r", " ".repeat(22));
        assert!(output.contains(&expected));
        assert!(!output.contains('\u{1b}'));
    }

    #[test]
    fn line_progress_finish_clears_and_prints_final_lines() {
        let mut buffer = Vec::new();
        {
            let mut ui = LineProgress::new(&mut buffer);
            ui.write_line("windows-x64.zip [#######---] 79%").unwrap();
            ui.finish(&["platform: windows-x64".to_string()]).unwrap();
        }
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("\rwindows-x64.zip [#######---] 79%\r"));
        assert!(output.contains("platform: windows-x64\n"));
        assert!(!output.contains("platform: windows-x64 "));
        assert!(!output.contains('\u{1b}'));
    }

    #[tokio::test]
    async fn ui_drains_pending_events_before_finish() {
        let (tx, mut rx) = mpsc::channel(8);
        tx.send(Event::Progress(Progress {
            label: "runtime".into(),
            received: 100,
            total: Some(100),
            done: true,
        }))
        .await
        .unwrap();
        drop(tx);

        let mut snapshot = Snapshot::default();
        assert!(!drain_events(&mut rx, &mut snapshot));
        let progress = snapshot.progress.unwrap();
        assert!(progress.done);
        assert_eq!(progress.received, progress.total.unwrap());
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
