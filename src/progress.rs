use std::time::Duration;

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultKey {
    Platform,
    RuntimeDirectory,
    Node,
    Ffmpeg,
    Ffprobe,
    Ytdlp,
}

impl ResultKey {
    pub fn cli_label(self) -> &'static str {
        match self {
            Self::Platform => "platform",
            Self::RuntimeDirectory => "runtime directory",
            Self::Node => "Node.js",
            Self::Ffmpeg => "FFmpeg",
            Self::Ffprobe => "ffprobe",
            Self::Ytdlp => "yt-dlp",
        }
    }

    pub fn panel_label(self) -> &'static str {
        match self {
            Self::Platform => "Platform",
            Self::RuntimeDirectory => "Runtime",
            other => other.cli_label(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResultRow {
    pub key: ResultKey,
    pub value: String,
}

impl ResultRow {
    /// FFmpeg / ffprobe の値から " Copyright" 以降を除く。
    pub fn display_value(&self) -> &str {
        match self.key {
            ResultKey::Ffmpeg | ResultKey::Ffprobe => self
                .value
                .split_once(" Copyright")
                .map_or(&self.value, |(before, _)| before),
            _ => &self.value,
        }
    }

    pub fn cli_line(&self) -> String {
        format!("{}: {}", self.key.cli_label(), self.value)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ResultData {
    pub rows: Vec<ResultRow>,
    pub elapsed: Duration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Bootstrap,
    Download,
}

/// 段階の表示単位。bootstrap は既存の8段階、download は専用ラベルを保持する。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StepRef {
    Bootstrap(Stage),
    Download(&'static str),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Completion {
    Success,
    Skipped,
    Aborted,
    Failed(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProgressEvent {
    PhaseStarted {
        phase: Phase,
    },
    StepStarted {
        phase: Phase,
        step: StepRef,
    },
    StepCompleted {
        phase: Phase,
        step: StepRef,
        completion: Completion,
    },
    ResultRow {
        row: ResultRow,
    },
    PhaseCompleted {
        phase: Phase,
        elapsed: Duration,
    },
    Failed {
        phase: Phase,
        message: String,
    },
    Finished {
        elapsed: Duration,
    },
}

/// 実行ごとに変わる値を落とした比較用の形。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventShape {
    PhaseStarted(Phase),
    StepStarted(StepRef),
    StepCompleted(StepRef, Completion),
    ResultRow(ResultKey),
    PhaseCompleted(Phase),
    Failed(Phase, String),
    Finished,
}

impl ProgressEvent {
    pub fn shape(&self) -> EventShape {
        match self {
            Self::PhaseStarted { phase } => EventShape::PhaseStarted(*phase),
            Self::StepStarted { step, .. } => EventShape::StepStarted(*step),
            Self::StepCompleted {
                step, completion, ..
            } => EventShape::StepCompleted(*step, completion.clone()),
            Self::ResultRow { row } => EventShape::ResultRow(row.key),
            Self::PhaseCompleted { phase, .. } => EventShape::PhaseCompleted(*phase),
            Self::Failed { phase, message } => EventShape::Failed(*phase, message.clone()),
            Self::Finished { .. } => EventShape::Finished,
        }
    }
}

pub trait EventSink {
    fn emit(&self, event: ProgressEvent);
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

#[cfg(test)]
mod tests;
