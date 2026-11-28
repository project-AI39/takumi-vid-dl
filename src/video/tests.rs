use anyhow::{anyhow, Result};
use std::cell::RefCell;
use std::ffi::OsString;
use std::future::Future;
use std::path::Path;

use crate::core::layout::RuntimePaths;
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

fn test_paths() -> RuntimePaths {
    RuntimePaths::new(Path::new("root"))
}

fn os(argv: &[&str]) -> Vec<OsString> {
    argv.iter().map(OsString::from).collect()
}

fn request(argv: &[&str], js: bool, ffmpeg: bool, encoding: bool) -> DownloadRequest {
    DownloadRequest {
        argv: os(argv),
        wants_js_default: js,
        wants_ffmpeg_default: ffmpeg,
        wants_encoding_default: encoding,
    }
}

fn js_default(paths: &RuntimePaths) -> Vec<OsString> {
    let mut runtime = OsString::from("node:");
    runtime.push(paths.node_dir.as_os_str());
    vec![OsString::from("--js-runtimes"), runtime]
}

fn ffmpeg_default(paths: &RuntimePaths) -> Vec<OsString> {
    vec![
        OsString::from("--ffmpeg-location"),
        paths.ffmpeg_dir.clone().into_os_string(),
    ]
}

fn encoding_default() -> Vec<OsString> {
    os(&["--encoding", "utf-8"])
}

#[test]
fn ytdlp_argv_adds_both_runtime_defaults() {
    let paths = test_paths();
    let req = request(
        &["--no-playlist", "https://example.test/v"],
        true,
        true,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(ffmpeg_default(&paths));
    expected.extend(os(&["--no-playlist", "https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths), expected);
}

#[test]
fn ytdlp_argv_omits_js_default_when_user_specifies() {
    let paths = test_paths();
    let req = request(
        &["--js-runtimes", "bun", "https://example.test/v"],
        false,
        true,
        false,
    );
    let mut expected = ffmpeg_default(&paths);
    expected.extend(os(&["--js-runtimes", "bun", "https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths), expected);
}

#[test]
fn ytdlp_argv_omits_ffmpeg_default_when_user_specifies() {
    let paths = test_paths();
    let req = request(
        &["--ffmpeg-location", "/opt/ffmpeg", "https://example.test/v"],
        true,
        false,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(os(&[
        "--ffmpeg-location",
        "/opt/ffmpeg",
        "https://example.test/v",
    ]));
    assert_eq!(ytdlp_argv(&req, &paths), expected);
}

#[test]
fn ytdlp_argv_omits_ffmpeg_default_for_inline_form() {
    let paths = test_paths();
    let req = request(
        &["--ffmpeg-location=/opt/ffmpeg", "https://example.test/v"],
        true,
        false,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(os(&[
        "--ffmpeg-location=/opt/ffmpeg",
        "https://example.test/v",
    ]));
    assert_eq!(ytdlp_argv(&req, &paths), expected);
}

#[test]
fn ytdlp_argv_keeps_separator_and_later_tokens() {
    let paths = test_paths();
    let req = request(
        &["https://example.test/v", "--", "--js-runtimes"],
        true,
        true,
        true,
    );
    let mut expected = js_default(&paths);
    expected.extend(ffmpeg_default(&paths));
    expected.extend(encoding_default());
    expected.extend(os(&["https://example.test/v", "--", "--js-runtimes"]));
    assert_eq!(ytdlp_argv(&req, &paths), expected);
}

#[test]
fn ytdlp_argv_adds_encoding_default_when_unspecified() {
    let paths = test_paths();
    let req = request(
        &["-o", "out.mp4", "https://example.test/v"],
        false,
        false,
        true,
    );
    let mut expected = encoding_default();
    expected.extend(os(&["-o", "out.mp4", "https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths), expected);
}

#[test]
fn ytdlp_argv_omits_encoding_default_when_user_specifies() {
    let paths = test_paths();
    let req = request(
        &["--encoding", "cp932", "https://example.test/v"],
        false,
        false,
        false,
    );
    assert_eq!(
        ytdlp_argv(&req, &paths),
        os(&["--encoding", "cp932", "https://example.test/v"])
    );
}

#[test]
fn ytdlp_argv_omits_encoding_default_for_inline_form() {
    let paths = test_paths();
    let req = request(
        &["--encoding=cp932", "https://example.test/v"],
        false,
        false,
        false,
    );
    assert_eq!(
        ytdlp_argv(&req, &paths),
        os(&["--encoding=cp932", "https://example.test/v"])
    );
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
