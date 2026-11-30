use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResultKey {
    Platform,
    RuntimeDirectory,
    YtdlpDirectory,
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
            Self::YtdlpDirectory => "yt-dlp directory",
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
            Self::YtdlpDirectory => "yt-dlp dir",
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
