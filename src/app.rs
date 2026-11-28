use std::io::{stderr, stdout, IsTerminal};

use anyhow::{Context, Result};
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
    let args = cli::Args::parse();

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

    if outcome.is_ok() {
        if let Some(request) = download_request(args) {
            let exe = download_workspace
                .paths
                .ytdlp_exe(download_workspace.platform);
            let argv = video::ytdlp_argv(&request, &download_workspace.paths);
            let command = video::command_display(&exe, &argv);
            let styled = stdout().is_terminal();
            let mut lines = ui::DownloadLines::new(stdout(), stderr());

            lines.section("Command", styled)?;
            for wrapped in ui::wrap_text(&command, 92) {
                lines.text(&wrapped)?;
            }
            lines.section("Download", styled)?;

            let mut ctx = video::DownloadContext {
                request,
                ..Default::default()
            };
            if let Err(error) = phase::run_phase(
                &mut ctx,
                &video::DownloadRunner::new(download_workspace, &lines),
                &NoopSink,
                |_| ResultData::default(),
            )
            .await
            {
                outcome = Err(error);
            }
            let label = ui::result_label(lines.stderr_lines(), ctx.last_exit_code);
            lines.result(&label, styled)?;
        }
    }
    outcome
}

/// 引数なしは bootstrap のみを意味する。引数がある場合だけ download 要求を作る。
fn download_request(args: cli::Args) -> Option<video::DownloadRequest> {
    if args.argv.is_empty() {
        return None;
    }
    Some(video::DownloadRequest {
        argv: args.argv,
        wants_js_default: args.wants_js_default,
        wants_ffmpeg_default: args.wants_ffmpeg_default,
        wants_encoding_default: args.wants_encoding_default,
    })
}

struct NoopSink;

impl EventSink for NoopSink {
    fn emit(&self, _event: ProgressEvent) {}
}

#[cfg(test)]
mod tests;
