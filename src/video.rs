use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;

use anyhow::{ensure, Result};

use crate::core::layout::RuntimePaths;
use crate::core::output::LineSink;
use crate::core::progress::{Outcome, Phase, StepRef};
use crate::infra::process;
use crate::infra::workspace::Workspace;
use crate::phase::PhaseRunner;

/// yt-dlp へ渡す argv と、ランタイム既定値の要否を保持する入力。
#[derive(Clone, Debug)]
pub struct DownloadRequest {
    pub argv: Vec<OsString>,
    pub wants_js_default: bool,
    pub wants_ffmpeg_default: bool,
    pub wants_encoding_default: bool,
}

impl Default for DownloadRequest {
    fn default() -> Self {
        Self {
            argv: Vec::new(),
            wants_js_default: true,
            wants_ffmpeg_default: true,
            wants_encoding_default: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DownloadStep {
    Prepare,
    Execute,
}

impl DownloadStep {
    pub fn label(self) -> &'static str {
        match self {
            DownloadStep::Prepare => "prepare",
            DownloadStep::Execute => "execute",
        }
    }
}

/// Prepare が確定させた実行情報。3つが同時に揃うことを型で保証する。
#[derive(Clone, Debug)]
pub struct Prepared {
    pub argv: Vec<OsString>,
    pub path: PathBuf,
    pub path_env: OsString,
}

#[derive(Clone, Debug, Default)]
pub struct DownloadContext {
    pub request: DownloadRequest,
    pub prepared: Option<Prepared>,
}

/// yt-dlp へ渡す argv を組み立てる。ユーザー引数は順序・内容を変えず、
/// ランタイム既定値は前方にだけ追加する。
pub fn ytdlp_argv(request: &DownloadRequest, paths: &RuntimePaths) -> Vec<OsString> {
    let mut argv = Vec::new();
    if request.wants_js_default {
        argv.push(OsString::from("--js-runtimes"));
        let mut runtime = OsString::from("node:");
        runtime.push(paths.node_dir.as_os_str());
        argv.push(runtime);
    }
    if request.wants_ffmpeg_default {
        argv.push(OsString::from("--ffmpeg-location"));
        argv.push(paths.ffmpeg_dir.clone().into_os_string());
    }
    if request.wants_encoding_default {
        argv.push(OsString::from("--encoding"));
        argv.push(OsString::from("utf-8"));
    }
    argv.extend(request.argv.iter().cloned());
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
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        async move {
            match step {
                DownloadStep::Prepare => {
                    let path = self.workspace.paths.ytdlp_exe(self.workspace.platform);
                    ensure!(
                        path.is_file(),
                        "yt-dlp が配置されていません: {}",
                        path.display()
                    );
                    let argv = ytdlp_argv(&ctx.request, &self.workspace.paths);
                    ctx.prepared = Some(Prepared {
                        argv,
                        path_env: process::yt_dlp_path_env(&self.workspace.paths)?,
                        path,
                    });
                    Ok(Outcome::Done)
                }
                DownloadStep::Execute => {
                    let prepared = ctx
                        .prepared
                        .take()
                        .ok_or_else(|| anyhow::anyhow!("ダウンロードが準備されていません"))?;
                    let status = process::run_ytdlp(
                        &prepared.path,
                        &prepared.argv,
                        &prepared.path_env,
                        self.lines.as_ref(),
                    )
                    .await?;
                    ensure!(status.success(), "yt-dlp が失敗しました: {status}");
                    Ok(Outcome::Done)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
