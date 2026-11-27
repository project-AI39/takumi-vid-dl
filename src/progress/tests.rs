use super::*;
use crate::bootstrap::BootstrapContext;
use crate::state::Component;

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
        lines: vec!["platform: windows-x64".into()],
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
            lines: vec!["platform: windows-x64".into()],
            elapsed: Duration::from_millis(10),
        },
    );
    assert!(failed.finished);
    assert!(failed.error.is_some());
    assert_eq!(failed.result.as_ref().unwrap().lines.len(), 1);
}

#[test]
fn context_slots_carry_stage_outputs() {
    let workspace = crate::workspace::discover(
        &std::env::temp_dir().join(format!("progress-ctx-{}", std::process::id())),
        crate::platform::detect().unwrap(),
    )
    .unwrap();
    let mut ctx = BootstrapContext::new(
        crate::state::State::default(),
        workspace,
        reqwest::Client::new(),
    );
    assert!(ctx.runtime_archive.is_none());
    assert!(ctx.runtime_manifest.is_none());
    assert!(ctx.changed.is_empty());
    assert!(ctx.ytdlp_artifact.is_none());
    assert!(ctx.versions.is_none());

    ctx.changed.insert(Component::Node);
    ctx.versions = Some(vec![crate::versions::VersionLine {
        tool: crate::versions::Tool::Node,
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
