use std::io::{stderr, stdout};

use anyhow::{Context, Result};
use tokio::sync::watch;

use crate::cli;
use crate::core::layout;
use crate::core::progress::{EventSink, ProgressEvent, ProgressState};
use crate::core::state::State;
use crate::infra::workspace::Workspace;
use crate::startup;

use crate::infra::http;
use crate::infra::workspace;
use crate::ui;
use crate::video;

impl EventSink for tokio::sync::watch::Sender<ProgressState> {
    fn emit(&self, event: ProgressEvent) {
        self.send_modify(|state| state.apply(event));
    }
}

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

    run_cli(args, workspace, state).await
}

/// bootstrap の後に download を実行する。出力は `Output` 1箇所へ集約する。
pub async fn run_cli(args: cli::Args, workspace: Workspace, state: State) -> Result<()> {
    let (tx, rx) = watch::channel(ProgressState::default());
    let output = ui::Output::new(stdout(), stderr());
    let output_ref = &output;
    let download_workspace = workspace.clone();

    let pipeline = async move {
        let mut outcome = startup::run(&tx, workspace, state, http::client()).await;
        if outcome.is_ok()
            && let Some(request) = download_request(args)
        {
            let exe = download_workspace
                .paths
                .ytdlp_exe(download_workspace.platform);
            let argv = video::ytdlp_argv(
                &request,
                &download_workspace.paths,
                &download_workspace.task_temp_root,
            );
            let command = video::command_display(&exe, &argv);
            tx.emit(ProgressEvent::DownloadStarted { command });

            match video::execute(&request, &download_workspace, output_ref).await {
                Ok(status) => {
                    let label = ui::result_label(output_ref.stderr_lines(), status.code());
                    tx.emit(ProgressEvent::DownloadFinished { label });
                    if !status.success() {
                        outcome = Err(anyhow::anyhow!("yt-dlp が失敗しました: {status}"));
                    }
                }
                Err(error) => {
                    let label = ui::result_label(output_ref.stderr_lines(), None);
                    tx.emit(ProgressEvent::DownloadFinished { label });
                    outcome = Err(error);
                }
            }
        }
        drop(tx);
        outcome
    };

    let mut rx = rx;
    let (_, outcome) = tokio::join!(output.render(&mut rx), pipeline);
    outcome
}

/// 引数なしは bootstrap のみを意味する。引数がある場合だけ download 要求を作る。
impl From<cli::Args> for video::DownloadRequest {
    fn from(args: cli::Args) -> Self {
        Self {
            argv: args.argv,
            wants_js_default: args.wants_js_default,
            wants_ffmpeg_default: args.wants_ffmpeg_default,
            wants_encoding_default: args.wants_encoding_default,
            wants_temp_paths_default: args.wants_temp_paths_default,
        }
    }
}

fn download_request(args: cli::Args) -> Option<video::DownloadRequest> {
    if args.argv.is_empty() {
        return None;
    }
    Some(args.into())
}

#[cfg(test)]
mod tests;
