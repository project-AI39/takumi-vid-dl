use anyhow::{anyhow, Result};
use std::cell::RefCell;
use std::future::Future;

use crate::core::progress::{
    Completion, EventShape, EventSink, Outcome, Phase, ProgressEvent, ResultData, StepRef,
};
use crate::phase::{run_phase, PhaseRunner};
use crate::video::*;

struct RecordingSink(RefCell<Vec<ProgressEvent>>);

impl EventSink for RecordingSink {
    fn emit(&self, event: ProgressEvent) {
        self.0.borrow_mut().push(event);
    }
}

struct ScriptedRunner<F> {
    script: F,
    calls: RefCell<Vec<DownloadStep>>,
}

impl<F> ScriptedRunner<F>
where
    F: Fn(DownloadStep) -> Result<Outcome>,
{
    fn new(script: F) -> Self {
        Self {
            script,
            calls: RefCell::new(Vec::new()),
        }
    }
}

impl<F> PhaseRunner for ScriptedRunner<F>
where
    F: Fn(DownloadStep) -> Result<Outcome>,
{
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
        _ctx: &'a mut DownloadContext,
    ) -> impl Future<Output = Result<Outcome>> + 'a {
        async move {
            self.calls.borrow_mut().push(step);
            (self.script)(step)
        }
    }
}

fn shapes(sink: &RecordingSink) -> Vec<EventShape> {
    sink.0.borrow().iter().map(ProgressEvent::shape).collect()
}

#[test]
fn ytdlp_argv_keeps_user_args_and_appends_url() {
    let args = ["--no-playlist".to_string(), "".to_string()];
    assert_eq!(
        ytdlp_argv("https://example.test/v", &args),
        ["--no-playlist", "", "https://example.test/v"]
    );
    assert_eq!(ytdlp_argv("url", &[]), ["url"]);
}

#[test]
fn runner_has_two_steps() {
    assert_eq!(
        DownloadRunner::steps(),
        &[DownloadStep::Prepare, DownloadStep::Execute]
    );
    assert_eq!(DownloadStep::Prepare.label(), "prepare");
    assert_eq!(DownloadStep::Execute.label(), "execute");
}

#[tokio::test]
async fn success_runs_prepare_then_execute() {
    let runner = ScriptedRunner::new(|step| match step {
        DownloadStep::Prepare | DownloadStep::Execute => Ok(Outcome::Done),
    });
    let sink = RecordingSink(RefCell::new(Vec::new()));
    let mut ctx = DownloadContext::default();

    run_phase(&mut ctx, &runner, &sink, |_| ResultData::default())
        .await
        .unwrap();

    assert_eq!(
        *runner.calls.borrow(),
        [DownloadStep::Prepare, DownloadStep::Execute]
    );
    assert_eq!(
        shapes(&sink),
        vec![
            EventShape::StepStarted(StepRef::Download("prepare")),
            EventShape::StepCompleted(StepRef::Download("prepare"), Completion::Success),
            EventShape::StepStarted(StepRef::Download("execute")),
            EventShape::StepCompleted(StepRef::Download("execute"), Completion::Success),
        ]
    );
}

#[tokio::test]
async fn failure_halts_execute() {
    let runner = ScriptedRunner::new(|step| match step {
        DownloadStep::Prepare => Err(anyhow!("bad url")),
        DownloadStep::Execute => unreachable!("execute must be halted"),
    });
    let sink = RecordingSink(RefCell::new(Vec::new()));
    let mut ctx = DownloadContext::default();

    assert!(
        run_phase(&mut ctx, &runner, &sink, |_| ResultData::default())
            .await
            .is_err()
    );

    assert_eq!(*runner.calls.borrow(), [DownloadStep::Prepare]);
    assert_eq!(
        shapes(&sink),
        vec![
            EventShape::StepStarted(StepRef::Download("prepare")),
            EventShape::StepCompleted(
                StepRef::Download("prepare"),
                Completion::Failed("bad url".into())
            ),
            EventShape::Failed(Phase::Download, "bad url".into()),
            EventShape::StepCompleted(StepRef::Download("execute"), Completion::Aborted),
            EventShape::Finished,
        ]
    );
}
