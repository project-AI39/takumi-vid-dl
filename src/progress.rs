use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use crate::preflight::Preflight;
use crate::state::Component;
use crate::verify::{AggregateManifest, Tools};
use crate::versions::VersionLine;
use time::OffsetDateTime;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    OsDetection,
    RuntimeDownload,
    RuntimeChecksum,
    RuntimeExtract,
    RuntimeInstall,
    YtdlpDownload,
    YtdlpInstall,
    VersionCheck,
}

impl Stage {
    pub const ALL: [Stage; 8] = [
        Stage::OsDetection,
        Stage::RuntimeDownload,
        Stage::RuntimeChecksum,
        Stage::RuntimeExtract,
        Stage::RuntimeInstall,
        Stage::YtdlpDownload,
        Stage::YtdlpInstall,
        Stage::VersionCheck,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Stage::OsDetection => "OS detection",
            Stage::RuntimeDownload => "Runtime download",
            Stage::RuntimeChecksum => "Runtime checksum",
            Stage::RuntimeExtract => "Runtime extract",
            Stage::RuntimeInstall => "Runtime install",
            Stage::YtdlpDownload => "yt-dlp download",
            Stage::YtdlpInstall => "yt-dlp install",
            Stage::VersionCheck => "Version check",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StageStatus {
    Pending,
    Running,
    Success,
    Skipped,
    Aborted,
    Failed(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Done,
    Skipped,
}

#[derive(Clone, Debug, Default)]
pub struct ResultData {
    pub lines: Vec<String>,
    pub elapsed: Duration,
}

#[derive(Clone, Debug)]
pub struct TempArtifact {
    pub path: PathBuf,
    pub name: String,
    pub sha256: String,
}

#[derive(Clone, Debug)]
pub struct BootstrapPlan {
    pub runtime_needed: bool,
    pub ytdlp_needed: bool,
}

impl BootstrapPlan {
    pub fn compute(state: &crate::state::State, now: OffsetDateTime) -> Self {
        let runtime_needed = Component::runtime_components()
            .iter()
            .any(|component| crate::state::needs_check(state, *component, now));
        let ytdlp_needed = crate::state::needs_check(state, Component::Ytdlp, now);
        Self {
            runtime_needed,
            ytdlp_needed,
        }
    }
}

#[derive(Debug)]
pub struct BootstrapContext {
    pub state: crate::state::State,
    pub preflight: Preflight,
    pub client: reqwest::Client,
    pub runtime_archive: Option<TempArtifact>,
    pub runtime_manifest: Option<AggregateManifest>,
    pub runtime_sums: Option<std::collections::HashMap<String, String>>,
    pub remote_tools: Option<Tools>,
    pub runtime_stage_dir: Option<PathBuf>,
    pub changed: HashSet<Component>,
    pub ytdlp_current: bool,
    pub ytdlp_tag: Option<String>,
    pub ytdlp_artifact: Option<TempArtifact>,
    pub versions: Option<Vec<VersionLine>>,
}

impl BootstrapContext {
    pub fn new(state: crate::state::State, preflight: Preflight, client: reqwest::Client) -> Self {
        Self {
            state,
            preflight,
            client,
            runtime_archive: None,
            runtime_manifest: None,
            runtime_sums: None,
            remote_tools: None,
            runtime_stage_dir: None,
            changed: HashSet::new(),
            ytdlp_current: false,
            ytdlp_tag: None,
            ytdlp_artifact: None,
            versions: None,
        }
    }

    pub fn local_tools(&self) -> Tools {
        let state = &self.state;
        Tools {
            node: state.component(Component::Node).installed_version.clone(),
            ffmpeg: state.component(Component::Ffmpeg).installed_version.clone(),
            ffprobe: state
                .component(Component::Ffprobe)
                .installed_version
                .clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProgressState {
    pub stages: Vec<(Stage, StageStatus)>,
    pub result: Option<ResultData>,
    pub error: Option<String>,
    pub finished: bool,
}

impl Default for ProgressState {
    fn default() -> Self {
        Self {
            stages: Stage::ALL
                .iter()
                .map(|stage| (*stage, StageStatus::Pending))
                .collect(),
            result: None,
            error: None,
            finished: false,
        }
    }
}

impl ProgressState {
    pub fn set(&mut self, stage: Stage, status: StageStatus) {
        if let Some(entry) = self.stages.iter_mut().find(|(id, _)| *id == stage) {
            entry.1 = status;
        }
    }

    pub fn finish_success(&mut self, result: ResultData) {
        self.result = Some(result);
        self.error = None;
        self.finished = true;
    }

    pub fn finish_error(&mut self, error: String, result: ResultData) {
        self.error = Some(error);
        self.result = Some(result);
        self.finished = true;
    }

    /// 失敗時点でまだ開始されていない段階を未実行として確定する。
    pub fn abort_pending(&mut self) {
        for (_, status) in self.stages.iter_mut() {
            if *status == StageStatus::Pending {
                *status = StageStatus::Aborted;
            }
        }
    }

    pub fn resolved(&self) -> usize {
        self.stages
            .iter()
            .filter(|(_, status)| matches!(status, StageStatus::Success | StageStatus::Skipped))
            .count()
    }

    pub fn skipped(&self) -> usize {
        self.stages
            .iter()
            .filter(|(_, status)| matches!(status, StageStatus::Skipped))
            .count()
    }

    pub fn failed(&self) -> bool {
        self.stages
            .iter()
            .any(|(_, status)| matches!(status, StageStatus::Failed(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let preflight = crate::preflight::check(
            &std::env::temp_dir().join(format!("progress-ctx-{}", std::process::id())),
            crate::platform::detect().unwrap(),
        )
        .unwrap();
        let mut ctx = BootstrapContext::new(
            crate::state::State::default(),
            preflight,
            reqwest::Client::new(),
        );
        assert!(ctx.runtime_archive.is_none());
        assert!(ctx.runtime_manifest.is_none());
        assert!(ctx.changed.is_empty());
        assert!(ctx.ytdlp_artifact.is_none());
        assert!(ctx.versions.is_none());

        ctx.changed.insert(Component::Node);
        ctx.versions = Some(vec![VersionLine {
            tool: crate::versions::Tool::Node,
            text: "v26.13.1".into(),
        }]);

        assert!(ctx.changed.contains(&Component::Node));
        assert_eq!(ctx.versions.as_ref().unwrap()[0].text, "v26.13.1");
        std::fs::remove_dir_all(&ctx.preflight.root).unwrap();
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
}
