use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum ResultKey {
    #[serde(rename = "platform")]
    Platform,
    #[serde(rename = "runtime dir")]
    RuntimeDirectory,
    #[serde(rename = "yt-dlp dir")]
    YtdlpDirectory,
    #[serde(rename = "Node.js")]
    Node,
    #[serde(rename = "FFmpeg")]
    Ffmpeg,
    #[serde(rename = "ffprobe")]
    Ffprobe,
    #[serde(rename = "yt-dlp")]
    Ytdlp,
}

impl ResultKey {
    /// ASCII 追記行で使用する正規ラベル。
    pub fn label(self) -> &'static str {
        match self {
            Self::Platform => "platform",
            Self::RuntimeDirectory => "runtime dir",
            Self::YtdlpDirectory => "yt-dlp dir",
            Self::Node => "Node.js",
            Self::Ffmpeg => "FFmpeg",
            Self::Ffprobe => "ffprobe",
            Self::Ytdlp => "yt-dlp",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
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
}

#[derive(Clone, Debug, Default)]
pub struct ResultData {
    pub rows: Vec<ResultRow>,
    pub elapsed: Duration,
}
