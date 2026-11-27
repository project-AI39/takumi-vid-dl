use anyhow::{anyhow, Context, Result};
use tokio::sync::mpsc;

use crate::platform;
use crate::preflight;
use crate::runtime;
use crate::state;
use crate::ui::{self, Event, StageEvent};
use crate::versions;
use crate::ytdlp;

pub async fn emit_stage(tx: &mpsc::Sender<Event>, event: StageEvent) {
    let _ = tx.send(Event::Stage(event)).await;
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
    let task_tx = tx.clone();

    let task = async move {
        let result = async {
            emit_stage(&task_tx, StageEvent::Started("OS detection".into())).await;
            emit_stage(&task_tx, StageEvent::Finished("OS detection".into())).await;

            runtime::ensure(&preflight, &mut state, &task_tx).await?;
            ytdlp::ensure(&preflight, &mut state, &task_tx).await?;

            emit_stage(&task_tx, StageEvent::Started("Version check".into())).await;
            let versions = versions::check_all(&preflight.runtime_root, preflight.platform)?;
            emit_stage(&task_tx, StageEvent::Finished("Version check".into())).await;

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
