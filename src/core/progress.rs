use std::collections::VecDeque;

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

pub use super::events::{
    Completion, DownloadIssueLevel, EventShape, EventSink, Phase, ProgressEvent, StepRef,
};
pub use super::result::{ResultData, ResultKey, ResultRow};

pub const DOWNLOAD_LOG_LINES: usize = 10;

#[derive(Clone, Debug)]
pub struct DownloadIssue {
    pub text: String,
    pub level: DownloadIssueLevel,
}

#[derive(Clone, Debug, Default)]
pub struct DownloadDisplay {
    pub command_lines: Vec<String>,
    pub logs: Vec<String>,
    pub issues: VecDeque<DownloadIssue>,
    pub stderr_lines: usize,
    pub result: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ProgressState {
    pub stages: Vec<(Stage, StageStatus)>,
    pub result: Option<ResultData>,
    pub error: Option<String>,
    pub finished: bool,
    pub download: Option<DownloadDisplay>,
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
            download: None,
        }
    }
}

impl EventSink for tokio::sync::watch::Sender<ProgressState> {
    fn emit(&self, event: ProgressEvent) {
        self.send_modify(|state| state.apply(event));
    }
}

impl ProgressState {
    /// イベントから状態を導く唯一の更新経路。
    pub fn apply(&mut self, event: ProgressEvent) {
        match event {
            ProgressEvent::PhaseStarted { .. } | ProgressEvent::PhaseCompleted { .. } => {}
            ProgressEvent::StepStarted { step, .. } => {
                if let StepRef::Bootstrap(stage) = step {
                    self.set(stage, StageStatus::Running);
                }
            }
            ProgressEvent::StepCompleted {
                step, completion, ..
            } => {
                let status = match completion {
                    Completion::Success => StageStatus::Success,
                    Completion::Skipped => StageStatus::Skipped,
                    Completion::Aborted => StageStatus::Aborted,
                    Completion::Failed(message) => StageStatus::Failed(message),
                };
                if let StepRef::Bootstrap(stage) = step {
                    self.set(stage, status);
                }
            }
            ProgressEvent::ResultRow { row } => {
                let result = self.result.get_or_insert_with(|| ResultData::default());
                result.rows.push(row);
            }
            ProgressEvent::Failed { message, .. } => {
                self.error = Some(message);
            }
            ProgressEvent::Finished { elapsed } => {
                let result = self.result.get_or_insert_with(|| ResultData::default());
                result.elapsed = elapsed;
                self.finished = true;
            }
            ProgressEvent::DownloadStarted { command_lines } => {
                self.download = Some(DownloadDisplay {
                    command_lines,
                    logs: Vec::new(),
                    issues: VecDeque::new(),
                    stderr_lines: 0,
                    result: None,
                });
            }
            ProgressEvent::DownloadLine { text, stderr } => {
                if let Some(download) = &mut self.download {
                    if download.logs.len() >= DOWNLOAD_LOG_LINES {
                        download.logs.remove(0);
                    }
                    download.logs.push(text);
                    if stderr {
                        download.stderr_lines += 1;
                    }
                }
            }
            ProgressEvent::DownloadIssue { text, level } => {
                if let Some(download) = &mut self.download {
                    if download.issues.len() >= DOWNLOAD_LOG_LINES {
                        download.issues.pop_front();
                    }
                    download.issues.push_back(DownloadIssue { text, level });
                }
            }
            ProgressEvent::DownloadFinished { label } => {
                if let Some(download) = &mut self.download {
                    download.result = Some(label);
                }
            }
        }
    }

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
