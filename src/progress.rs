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

#[derive(Clone, Debug, PartialEq)]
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
mod tests;
