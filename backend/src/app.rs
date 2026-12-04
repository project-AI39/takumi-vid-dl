use std::io::{stderr, stdout};

use anyhow::Result;
use tokio::sync::watch;

use crate::core::progress::{EventSink, ProgressEvent, ProgressState};
use crate::core::state::State;
use crate::infra::fs_setup;
use crate::infra::http;
use crate::infra::paths::Workspace;
use crate::infra::state_store;
use crate::startup;
use crate::ui;
use crate::video;

impl EventSink for tokio::sync::watch::Sender<ProgressState> {
    fn emit(&self, event: ProgressEvent) {
        self.send_modify(|state| state.apply(event));
    }
}

/// フェーズ順とイベント channel / UI task の寿命を所有する。
pub async fn run() -> Result<()> {
    let request = video::DownloadRequest::parse();

    let workspace = fs_setup::discover_from_exe()?;
    let state = state_store::load(&workspace.state_path)?;

    run_cli(request, workspace, state).await
}

/// bootstrap の後に download を実行する。出力は `Output` 1箇所へ集約する。
/// 管制順序は GUI 側 `lib.rs` Tauri commands と同順（bootstrap→download→通知）。
pub async fn run_cli(
    request: video::DownloadRequest,
    workspace: Workspace,
    state: State,
) -> Result<()> {
    let (tx, rx) = watch::channel(ProgressState::default());
    let output = ui::Output::new(stdout(), stderr());
    let output_ref = &output;
    let download_workspace = workspace.clone();

    let pipeline = async move {
        let mut outcome = startup::run(&tx, workspace, state, http::client()).await;
        if outcome.is_ok()
            && let Some(request) = download_request(request)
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
fn download_request(request: video::DownloadRequest) -> Option<video::DownloadRequest> {
    if request.argv.is_empty() {
        return None;
    }
    Some(request)
}

#[cfg(test)]
mod tests;
