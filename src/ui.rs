use std::io::{stdout, IsTerminal, Write};
use std::time::Duration;

use anyhow::Result;
use tokio::sync::watch;

use crate::core::output::LineSink;
use crate::core::progress::{ProgressState, Stage, StageStatus};
pub mod render;
pub use render::*;

/// yt-dlp の行を端末へ出す本番実装。
pub struct TerminalLines;

impl LineSink for TerminalLines {
    fn line(&self, text: &str, stderr: bool) {
        if stderr {
            eprintln!("{text}");
        } else {
            println!("{text}");
        }
    }
}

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
        let closed = tokio::select! {
            changed = rx.changed() => changed.is_err(),
            _ = ticker.tick() => { frame += 1; false }
        };
        {
            let state = rx.borrow_and_update();
            writer.draw(&render_panel(&state, frame))?;
        }
        if closed {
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
            (state.error.clone(), state.result.clone())
        };

        if rx.changed().await.is_err() {
            if let Some(error) = snapshot.0 {
                println!("error: {error}");
            } else if let Some(result) = snapshot.1 {
                for row in result.rows {
                    println!("{}", row.cli_line());
                }
            }
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
