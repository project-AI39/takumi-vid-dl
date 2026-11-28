use anyhow::{Context, Result};
use time::OffsetDateTime;
use tokio::sync::watch;

use crate::cli;
use crate::core::layout;
use crate::core::progress::{EventSink, ProgressEvent, ProgressState, ResultData};
use crate::startup;

use crate::infra::http;
use crate::infra::workspace;
use crate::phase;
use crate::ui;
use crate::video;

/// フェーズ順とイベント channel / UI task の寿命を所有する。
pub async fn run() -> Result<()> {
    let args = cli::Args::parse()?;

    let executable = std::env::current_exe().context("cannot determine executable path")?;
    let root = executable
        .parent()
        .ok_or_else(|| anyhow::anyhow!("executable has no parent directory"))?;
    let detected = layout::detect()?;
    let workspace = workspace::discover(root, detected)?;
    let state = workspace::load(&workspace.state_path)?;

    let (tx, rx) = watch::channel(ProgressState::default());
    let ui_task = tokio::spawn(ui::run(rx));

    let download_workspace = workspace.clone();
    let mut outcome = startup::run(&tx, workspace, state, http::client()).await;

    // bootstrap の最終パネルを確定させてから、download の行出力を始める。
    drop(tx);
    ui_task.await.context("ui task failed")??;

    if outcome.is_ok() && args.has_url() {
        let mut ctx = video::DownloadContext {
            request: video::DownloadRequest {
                url: args.url.clone(),
                ytdlp_args: args.ytdlp_args.clone(),
            },
            ..Default::default()
        };
        if let Err(error) = phase::run_phase(
            &mut ctx,
            &video::DownloadRunner::new(download_workspace, Box::new(ui::TerminalLines)),
            &NoopSink,
            OffsetDateTime::now_utc(),
            |_| ResultData::default(),
        )
        .await
        {
            outcome = Err(error);
        }
    }
    outcome
}

struct NoopSink;

impl EventSink for NoopSink {
    fn emit(&self, _event: ProgressEvent) {}
}
