use std::io::{stderr, stdout, IsTerminal};

use anyhow::{Context, Result};
use tokio::sync::watch;

use crate::cli;
use crate::core::layout;
use crate::core::progress::{EventSink, ProgressEvent, ProgressState, ResultData};
use crate::core::state::State;
use crate::infra::workspace::Workspace;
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

    // フル画面 TUI は無効化済み。常に追記行 ASCII ルートを使う。
    // if use_tui_mode(&args, stdin().is_terminal(), stdout().is_terminal()) {
    //     return run_tui(workspace, state).await;
    // }

    run_legacy(args, workspace, state).await
}

/// 引数なしで stdin と stdout が両方 TTY のときだけフル画面 UI を使う。
///
/// 片方でも TTY でなければキー入力または描画ができないため、既存ルートへ戻す。
#[allow(dead_code)]
pub(crate) fn use_tui_mode(_args: &cli::Args, _stdin_tty: bool, _stdout_tty: bool) -> bool {
    // フル画面 TUI 無効化: 常に false。
    false
}

// フル画面 TUI 無効化済み。
// async fn run_tui(workspace: Workspace, state: State) -> Result<()> {
//     let (tx, rx) = watch::channel(ProgressState::default());
//     let ytdlp_path = workspace.paths.ytdlp_exe(workspace.platform);
//     let (ui_result, outcome) = tokio::join!(
//         ui::tui::run(rx, ytdlp_path),
//         startup::run(&tx, workspace, state, http::client())
//     );
//     combine_tui_outcomes(ui_result, outcome)
// }

// フル画面 TUI 無効化済み。
// fn combine_tui_outcomes(ui: Result<()>, bootstrap: Result<()>) -> Result<()> {
//     bootstrap?;
//     ui
// }

/// 引数あり／非 TTY の既存ルート。bootstrap の後に download を実行する。
async fn run_legacy(args: cli::Args, workspace: Workspace, state: State) -> Result<()> {
    let (tx, rx) = watch::channel(ProgressState::default());
    let ui_task = tokio::spawn(ui::run(rx));

    let download_workspace = workspace.clone();
    let mut outcome = startup::run(&tx, workspace, state, http::client()).await;

    if outcome.is_ok() {
        if let Some(request) = download_request(args) {
            let exe = download_workspace
                .paths
                .ytdlp_exe(download_workspace.platform);
            let argv = video::ytdlp_argv(&request, &download_workspace.paths);
            let command = video::command_display(&exe, &argv);
            let command_lines = vec![command];
            tx.emit(ProgressEvent::DownloadStarted { command_lines });

            let output = download_output(stdout().is_terminal());

            let mut ctx = video::DownloadContext {
                request,
                ..Default::default()
            };
            if let Err(error) = phase::run_phase(
                &mut ctx,
                &video::DownloadRunner::new(download_workspace, &output),
                &NoopSink,
                |_| ResultData::default(),
            )
            .await
            {
                outcome = Err(error);
            }
            let label = ui::result_label(output.stderr_lines(), ctx.last_exit_code);
            tx.emit(ProgressEvent::DownloadFinished { label });
        }
    }

    drop(tx);
    ui_task.await.context("ui task failed")??;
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

/// 引数あり起動の yt-dlp 出力先。TTY の有無にかかわらず行を直接出力する。
fn download_output(_stdout_tty: bool) -> ui::PlainLineSink<std::io::Stdout, std::io::Stderr> {
    ui::PlainLineSink::new(stdout(), stderr())
}

struct NoopSink;

impl EventSink for NoopSink {
    fn emit(&self, _event: ProgressEvent) {}
}

#[cfg(test)]
mod tests;
