use super::*;
use crate::bootstrap::BootstrapContext;
use crate::core::state::Component;
use std::time::Duration;

#[test]
fn result_keys_keep_cli_and_panel_labels() {
    assert_eq!(ResultKey::Platform.cli_label(), "platform");
    assert_eq!(ResultKey::Platform.panel_label(), "Platform");
    assert_eq!(ResultKey::RuntimeDirectory.cli_label(), "runtime directory");
    assert_eq!(ResultKey::RuntimeDirectory.panel_label(), "Runtime");
    assert_eq!(ResultKey::Node.cli_label(), "Node.js");
    assert_eq!(ResultKey::Ffmpeg.panel_label(), "FFmpeg");
    assert_eq!(ResultKey::Ffprobe.cli_label(), "ffprobe");
    assert_eq!(ResultKey::Ytdlp.cli_label(), "yt-dlp");
}

#[test]
fn result_row_drops_copyright_only_for_ffmpeg_family() {
    let row = ResultRow {
        key: ResultKey::Ffmpeg,
        value: "ffmpeg version 9.0.2 Copyright (c) 2000-2026".into(),
    };
    assert_eq!(row.display_value(), "ffmpeg version 9.0.2");
    assert_eq!(
        row.cli_line(),
        "FFmpeg: ffmpeg version 9.0.2 Copyright (c) 2000-2026"
    );
    let node = ResultRow {
        key: ResultKey::Node,
        value: "v26.13.1".into(),
    };
    assert_eq!(node.display_value(), "v26.13.1");
    assert_eq!(node.cli_line(), "Node.js: v26.13.1");
}

#[test]
fn apply_runs_start_then_terminal_and_keeps_partial_result() {
    let mut state = ProgressState::default();
    state.apply(ProgressEvent::StepStarted {
        phase: Phase::Bootstrap,
        step: StepRef::Bootstrap(Stage::OsDetection),
    });
    assert_eq!(state.stages[0].1, StageStatus::Running);
    state.apply(ProgressEvent::StepCompleted {
        phase: Phase::Bootstrap,
        step: StepRef::Bootstrap(Stage::OsDetection),
        completion: Completion::Success,
    });
    assert_eq!(state.stages[0].1, StageStatus::Success);
    state.apply(ProgressEvent::StepStarted {
        phase: Phase::Bootstrap,
        step: StepRef::Bootstrap(Stage::RuntimeDownload),
    });
    state.apply(ProgressEvent::StepCompleted {
        phase: Phase::Bootstrap,
        step: StepRef::Bootstrap(Stage::RuntimeDownload),
        completion: Completion::Failed("boom".into()),
    });
    state.apply(ProgressEvent::StepCompleted {
        phase: Phase::Bootstrap,
        step: StepRef::Bootstrap(Stage::RuntimeChecksum),
        completion: Completion::Aborted,
    });
    state.apply(ProgressEvent::ResultRow {
        row: ResultRow {
            key: ResultKey::Platform,
            value: "windows-x64".into(),
        },
    });
    state.apply(ProgressEvent::Failed {
        phase: Phase::Bootstrap,
        message: "boom".into(),
    });
    state.apply(ProgressEvent::Finished {
        elapsed: Duration::from_millis(5),
    });
    assert!(state.finished);
    assert_eq!(state.error.as_deref(), Some("boom"));
    assert_eq!(state.result.as_ref().unwrap().rows.len(), 1);
    assert_eq!(state.stages[2].1, StageStatus::Aborted);
}

#[test]
fn stage_all_has_eight_stages_including_install() {
    assert_eq!(Stage::ALL.len(), 8);
    assert!(Stage::ALL.contains(&Stage::YtdlpInstall));
    assert_eq!(Stage::YtdlpInstall.label(), "yt-dlp install");
}

#[test]
fn initial_state_has_all_stages_pending() {
    let state = ProgressState::default();
    assert_eq!(state.stages.len(), 8);
    assert!(state
        .stages
        .iter()
        .all(|(_, status)| *status == StageStatus::Pending));
    assert_eq!(state.resolved(), 0);
}

#[test]
fn set_changes_one_stage_once() {
    let mut state = ProgressState::default();
    state.set(Stage::RuntimeDownload, StageStatus::Running);
    assert_eq!(state.stages[1].1, StageStatus::Running);
    state.set(Stage::RuntimeDownload, StageStatus::Success);
    assert_eq!(state.stages[1].1, StageStatus::Success);
    assert_eq!(state.stages[2].1, StageStatus::Pending);
}

#[test]
fn finish_keeps_result_and_error_separate() {
    let mut state = ProgressState::default();
    let result = ResultData {
        rows: vec![ResultRow {
            key: ResultKey::Platform,
            value: "windows-x64".into(),
        }],
        elapsed: Duration::from_millis(1200),
    };
    state.finish_success(result);
    assert!(state.finished);
    assert!(state.result.is_some());
    assert!(state.error.is_none());

    let mut failed = ProgressState::default();
    failed.finish_error(
        "boom".into(),
        ResultData {
            rows: vec![ResultRow {
                key: ResultKey::Platform,
                value: "windows-x64".into(),
            }],
            elapsed: Duration::from_millis(10),
        },
    );
    assert!(failed.finished);
    assert!(failed.error.is_some());
    assert_eq!(failed.result.as_ref().unwrap().rows.len(), 1);
}

#[test]
fn context_slots_carry_stage_outputs() {
    let workspace = crate::infra::workspace::discover(
        &std::env::temp_dir().join(format!("progress-ctx-{}", std::process::id())),
        crate::core::layout::detect().unwrap(),
    )
    .unwrap();
    let plan = crate::bootstrap::BootstrapPlan::compute(
        &crate::core::state::State::default(),
        time::OffsetDateTime::now_utc(),
    );
    let mut ctx = BootstrapContext::new(
        crate::core::state::State::default(),
        workspace,
        reqwest::Client::new(),
        plan,
    );
    assert!(ctx.runtime_archive.is_none());
    assert!(ctx.runtime_manifest.is_none());
    assert!(ctx.changed.is_empty());
    assert!(ctx.ytdlp_artifact.is_none());
    assert!(ctx.versions.is_none());

    ctx.changed.insert(Component::Node);
    ctx.versions = Some(vec![crate::core::versions::VersionLine {
        tool: crate::core::versions::Tool::Node,
        text: "v26.13.1".into(),
    }]);

    assert!(ctx.changed.contains(&Component::Node));
    assert_eq!(ctx.versions.as_ref().unwrap()[0].text, "v26.13.1");
    std::fs::remove_dir_all(&ctx.workspace.root).unwrap();
}

#[test]
fn counts_include_skipped_and_failed() {
    let mut state = ProgressState::default();
    state.set(Stage::OsDetection, StageStatus::Success);
    state.set(Stage::RuntimeDownload, StageStatus::Skipped);
    state.set(Stage::RuntimeChecksum, StageStatus::Skipped);
    state.set(Stage::YtdlpDownload, StageStatus::Failed("x".into()));
    assert_eq!(state.resolved(), 3);
    assert_eq!(state.skipped(), 2);
    assert!(state.failed());
}

#[test]
fn aborted_stages_are_not_counted() {
    let mut state = ProgressState::default();
    state.set(Stage::OsDetection, StageStatus::Success);
    state.abort_pending();
    assert_eq!(state.resolved(), 1);
    assert_eq!(state.stages[1].1, StageStatus::Aborted);
    assert!(state
        .stages
        .iter()
        .all(|(_, status)| *status != StageStatus::Pending));
}
