use anyhow::{anyhow, Context, Result};
use tokio::sync::mpsc;

use crate::platform;
use crate::preflight;
use crate::runtime;
use crate::state;
use crate::ui::{self, Event};
use crate::versions;
use crate::ytdlp;

pub use crate::ui::{Stage, StageStatus};

pub async fn emit_stage(tx: &mpsc::Sender<Event>, stage: Stage, status: StageStatus) {
    let _ = tx.send(Event::Stage(stage, status)).await;
}

pub async fn run() -> Result<Vec<String>> {
    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow!("executable has no parent directory"))?;
    let detected = platform::detect()?;
    let preflight = preflight::check(root, detected)?;
    let mut state = state::load(&preflight.state_path)?;

    let (tx, mut rx) = mpsc::channel(64);
    let (progress_tx, mut progress_rx) = mpsc::channel(64);
    let task_tx = tx.clone();
    let forward_tx = tx.clone();
    tokio::spawn(async move {
        while let Some(progress) = progress_rx.recv().await {
            let _ = forward_tx.send(Event::Progress(progress)).await;
        }
    });

    let task = async move {
        let result = async {
            emit_stage(&task_tx, Stage::Preflight, StageStatus::Success).await;
            emit_stage(&task_tx, Stage::PlatformDetect, StageStatus::Success).await;

            emit_stage(&task_tx, Stage::Runtime, StageStatus::Running).await;
            runtime::ensure(&preflight, &mut state, &progress_tx).await?;
            emit_stage(&task_tx, Stage::Runtime, StageStatus::Success).await;

            emit_stage(&task_tx, Stage::Ytdlp, StageStatus::Running).await;
            ytdlp::ensure(&preflight, &mut state, &progress_tx).await?;
            emit_stage(&task_tx, Stage::Ytdlp, StageStatus::Success).await;

            emit_stage(&task_tx, Stage::Versions, StageStatus::Running).await;
            let versions = versions::check_all(&preflight.runtime_root, preflight.platform)?;
            emit_stage(&task_tx, Stage::Versions, StageStatus::Success).await;

            let mut lines = vec![
                format!("platform: {}", preflight.platform.id()),
                format!("runtime directory: {}", preflight.runtime_root.display()),
            ];
            for version in versions {
                lines.push(format!("{}: {}", version.tool.name(), version.text));
            }
            Ok(lines)
        }
        .await;

        match &result {
            Ok(lines) => {
                for line in lines {
                    let _ = task_tx.send(Event::Log(line.clone())).await;
                }
            }
            Err(error) => {
                let _ = task_tx.send(Event::Log(format!("error: {error:#}"))).await;
            }
        }
        result
    };

    drop(tx);
    ui::run(&mut rx, task).await
}
