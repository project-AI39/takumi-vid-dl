use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;

use anyhow::{ensure, Result};
use time::OffsetDateTime;

use crate::core::output::LineSink;
use crate::core::progress::{EventSink, Outcome, Phase, ResultData, StepRef};
use crate::infra::process;
use crate::infra::workspace::Workspace;
use crate::phase::PhaseRunner;

/// URL と yt-dlp 引数を保持する入力。
#[derive(Clone, Debug, Default)]
pub struct DownloadRequest {
    pub url: Option<String>,
    pub ytdlp_args: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DownloadStep {
    Prepare,
    Execute,
}

impl DownloadStep {
    pub fn label(self) -> &'static str {
        match self {
            Self::Prepare => "prepare",
            Self::Execute => "execute",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DownloadContext {
    pub request: DownloadRequest,
    pub argv: Vec<String>,
    pub ytdlp_path: Option<PathBuf>,
    pub path_env: Option<OsString>,
}

/// yt-dlp へ渡す argv を組み立てる。ユーザー引数は順序・内容を変えず、
/// URL は yt-dlp の慣例に合わせて末尾へ置く。
pub fn ytdlp_argv(url: &str, ytdlp_args: &[String]) -> Vec<String> {
    let mut argv = ytdlp_args.to_vec();
    argv.push(url.to_string());
    argv
}

pub struct DownloadRunner {
    pub workspace: Workspace,
    pub lines: Box<dyn LineSink>,
}

impl DownloadRunner {
    pub fn new(workspace: Workspace, lines: Box<dyn LineSink>) -> Self {
        Self { workspace, lines }
    }
}

impl PhaseRunner for DownloadRunner {
    type Step = DownloadStep;
    type Context = DownloadContext;

    const PHASE: Phase = Phase::Download;

    fn steps() -> &'static [DownloadStep] {
        &[DownloadStep::Prepare, DownloadStep::Execute]
    }

    fn step_ref(step: DownloadStep) -> StepRef {
        StepRef::Download(step.label())
    }

    fn run<'a>(
        &'a self,
        step: DownloadStep,
        ctx: &'a mut DownloadContext,
        _sink: &'a dyn EventSink,
        _partial: ResultData,
        _now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        async move {
            match step {
                DownloadStep::Prepare => {
                    let url = ctx
                        .request
                        .url
                        .as_deref()
                        .ok_or_else(|| anyhow::anyhow!("URL が指定されていません"))?;
                    ensure!(!url.is_empty(), "URL が空です");
                    let path = self.workspace.paths.ytdlp_exe(self.workspace.platform);
                    ensure!(
                        path.is_file(),
                        "yt-dlp が配置されていません: {}",
                        path.display()
                    );
                    ctx.argv = ytdlp_argv(url, &ctx.request.ytdlp_args);
                    ctx.path_env = Some(process::yt_dlp_path_env(&self.workspace.paths)?);
                    ctx.ytdlp_path = Some(path);
                    Ok(Outcome::Done)
                }
                DownloadStep::Execute => {
                    let path = ctx
                        .ytdlp_path
                        .take()
                        .ok_or_else(|| anyhow::anyhow!("yt-dlp のパスが未確定です"))?;
                    let path_env = ctx
                        .path_env
                        .as_deref()
                        .ok_or_else(|| anyhow::anyhow!("PATH が未確定です"))?;
                    let status =
                        process::run_ytdlp(&path, &ctx.argv, path_env, self.lines.as_ref()).await?;
                    ensure!(status.success(), "yt-dlp が失敗しました: {status}");
                    Ok(Outcome::Done)
                }
            }
        }
    }
}
