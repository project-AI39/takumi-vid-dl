/// core の下位モデル。Stage / StageStatus / Outcome は framework に依存しない。
/// CHK行ラベル対応: `Stage::label`（`os/runtime dl/...`）に対し
/// RUNTIME行は `ResultKey::label`（`platform/runtime dir/...`）を使う。
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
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
            Stage::OsDetection => "os",
            Stage::RuntimeDownload => "runtime dl",
            Stage::RuntimeChecksum => "checksum",
            Stage::RuntimeExtract => "extract",
            Stage::RuntimeInstall => "install",
            Stage::YtdlpDownload => "yt-dlp dl",
            Stage::YtdlpInstall => "yt-dlp install",
            Stage::VersionCheck => "version",
        }
    }

    pub fn description(self) -> &'static str {
        // GUI表示は Bootstrap.svelte の STAGE_DESCRIPTIONS を参照。文言一致は求めず件数のみCI guard。
        match self {
            Stage::OsDetection => "detecting host platform",
            Stage::RuntimeDownload => "downloading runtime archive",
            Stage::RuntimeChecksum => "verifying runtime checksum",
            Stage::RuntimeExtract => "extracting runtime archive",
            Stage::RuntimeInstall => "installing runtime files",
            Stage::YtdlpDownload => "downloading yt-dlp",
            Stage::YtdlpInstall => "installing yt-dlp",
            Stage::VersionCheck => "checking tool & runtime versions",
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
    /// 検証済み。実体DLの有無は問わない（メタ情報のみ確定を含む）。
    /// 表示は `[ OK ]` に写像される。
    Done,
    /// 期限内で実在確認済みのため何もしない。表示は `[ SKIP ]`。
    Skipped,
}
