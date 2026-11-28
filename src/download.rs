use std::future::Future;

use anyhow::Result;
use time::OffsetDateTime;

use crate::core::progress::{EventSink, Outcome, Phase, ResultData, StepRef};
use crate::phase::PhaseRunner;

/// 将来 URL と yt-dlp 引数を保持する入力。この change では空の型だけを用意する。
#[derive(Clone, Debug, Default)]
pub struct DownloadRequest {
    pub url: Option<String>,
    pub ytdlp_args: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DownloadStep {
    Prepare,
}

impl DownloadStep {
    pub fn label(self) -> &'static str {
        match self {
            Self::Prepare => "prepare",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DownloadContext {
    pub request: DownloadRequest,
}

pub struct DownloadRunner;

impl PhaseRunner for DownloadRunner {
    type Step = DownloadStep;
    type Context = DownloadContext;

    const PHASE: Phase = Phase::Download;

    fn steps() -> &'static [DownloadStep] {
        &[DownloadStep::Prepare]
    }

    fn step_ref(step: DownloadStep) -> StepRef {
        StepRef::Download(step.label())
    }

    fn run<'a>(
        &'a self,
        _step: DownloadStep,
        _ctx: &'a mut DownloadContext,
        _sink: &'a dyn EventSink,
        _partial: ResultData,
        _now: OffsetDateTime,
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        async { Ok(Outcome::Skipped) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_has_prepare_step_and_no_url() {
        let ctx = DownloadContext::default();
        assert!(ctx.request.url.is_none());
        assert!(ctx.request.ytdlp_args.is_empty());
        assert_eq!(DownloadRunner::steps(), &[DownloadStep::Prepare]);
    }
}
