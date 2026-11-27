use anyhow::{Context, Result};
use time::OffsetDateTime;
use tokio::sync::watch;

use crate::bootstrap;
use crate::cli;
use crate::download;
use crate::net;
use crate::phase;
use crate::platform;
use crate::progress::{ProgressState, ResultData};
use crate::state;
use crate::ui;
use crate::workspace;

/// フェーズ順とイベント channel / UI task の寿命を所有する。
pub async fn run() -> Result<Vec<String>> {
    let args = cli::Args::parse()?;

    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow::anyhow!("executable has no parent directory"))?;
    let detected = platform::detect()?;
    let workspace = workspace::discover(root, detected)?;
    let state = state::load(&workspace.state_path)?;

    let (tx, rx) = watch::channel(ProgressState::default());
    let ui_task = tokio::spawn(ui::run(rx));

    let lines = bootstrap::run(&tx, workspace, state, net::client()).await;

    if lines.is_ok() && args.has_url() {
        let mut ctx = download::DownloadContext {
            request: download::DownloadRequest {
                url: args.url.clone(),
                ytdlp_args: args.ytdlp_args.clone(),
            },
        };
        phase::run_phase(
            &mut ctx,
            &download::DownloadRunner,
            &tx,
            OffsetDateTime::now_utc(),
            |_| ResultData::default(),
        )
        .await?;
    }

    drop(tx);
    ui_task.await.context("ui task failed")??;
    lines
}
