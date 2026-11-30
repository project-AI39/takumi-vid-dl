use std::io::{stderr, stdin, stdout, IsTerminal};

use anyhow::{Context, Result};
use tokio::sync::watch;

use crate::cli;
use crate::core::layout;
use crate::core::output::LineSink;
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

    if use_tui_mode(&args, stdin().is_terminal(), stdout().is_terminal()) {
        return run_tui(workspace, state).await;
    }

    run_legacy(args, workspace, state).await
}

/// 引数なしで stdin と stdout が両方 TTY のときだけフル画面 UI を使う。
///
/// 片方でも TTY でなければキー入力または描画ができないため、既存ルートへ戻す。
pub(crate) fn use_tui_mode(args: &cli::Args, stdin_tty: bool, stdout_tty: bool) -> bool {
    args.argv.is_empty() && stdin_tty && stdout_tty
}

/// bootstrap をフル画面 UI と並走させ、UI 終了後にその結果を返す。
async fn run_tui(workspace: Workspace, state: State) -> Result<()> {
    let (tx, rx) = watch::channel(ProgressState::default());
    let ytdlp_path = workspace.paths.ytdlp_exe(workspace.platform);
    let (ui_result, outcome) = tokio::join!(
        ui::tui::run(rx, ytdlp_path),
        startup::run(&tx, workspace, state, http::client())
    );
    combine_tui_outcomes(ui_result, outcome)
}

/// bootstrap の失敗が終了コードを決定する。UI 側のエラーはそれに次ぐ。
fn combine_tui_outcomes(ui: Result<()>, bootstrap: Result<()>) -> Result<()> {
    bootstrap?;
    ui
}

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
            let command_lines = ui::wrap_text(&command, ui::render::CONTENT_WIDTH);
            tx.emit(ProgressEvent::DownloadStarted { command_lines });

            let output = if stdout().is_terminal() {
                DownloadOutput::State(ui::StateLineSink::new(tx.clone()))
            } else {
                DownloadOutput::Plain(ui::PlainLineSink::new(stdout(), stderr()))
            };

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

enum DownloadOutput {
    State(ui::StateLineSink),
    Plain(ui::PlainLineSink<std::io::Stdout, std::io::Stderr>),
}

impl DownloadOutput {
    fn stderr_lines(&self) -> usize {
        match self {
            Self::State(sink) => sink.stderr_lines(),
            Self::Plain(sink) => sink.stderr_lines(),
        }
    }
}

impl LineSink for DownloadOutput {
    fn line(&self, text: &str, stderr: bool) {
        match self {
            Self::State(sink) => sink.line(text, stderr),
            Self::Plain(sink) => sink.line(text, stderr),
        }
    }
}

struct NoopSink;

impl EventSink for NoopSink {
    fn emit(&self, _event: ProgressEvent) {}
}

#[cfg(test)]
mod tests;
