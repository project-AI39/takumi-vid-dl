use std::collections::HashSet;
use std::path::PathBuf;

use time::OffsetDateTime;

use crate::core::state::{self, Component};
use crate::core::verify::{AggregateManifest, ToolVersions};
use crate::core::versions::VersionLine;
use crate::infra::http::DownloadedFile;
use crate::infra::paths::Workspace;

/// runtime 側の確定計画。時刻要否と欠落を起動時に一括確定する。
#[derive(Clone, Debug, Default)]
pub struct RuntimePlan {
    pub check_due: bool,
    pub missing: HashSet<Component>,
}

/// yt-dlp 側の確定計画。
#[derive(Clone, Debug, Default)]
pub struct YtdlpPlan {
    pub check_due: bool,
    pub missing: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BootstrapPlan {
    pub runtime: RuntimePlan,
    pub ytdlp: YtdlpPlan,
}

impl BootstrapPlan {
    /// 時刻＋実在確認を一括確定する。step側で再検出しない。
    pub fn compute(
        state: &crate::core::state::State,
        workspace: &Workspace,
        now: OffsetDateTime,
    ) -> Self {
        let check_due = Component::runtime_components()
            .iter()
            .any(|component| state::needs_check(state, *component, now));
        let missing = crate::startup::runtime::missing_components(workspace);
        let ytdlp_due = state::needs_check(state, Component::Ytdlp, now);
        let ytdlp_missing = crate::startup::ytdlp::binary_missing(workspace);
        Self {
            runtime: RuntimePlan { check_due, missing },
            ytdlp: YtdlpPlan {
                check_due: ytdlp_due,
                missing: ytdlp_missing,
            },
        }
    }

    pub fn runtime_needed(&self) -> bool {
        self.runtime.check_due || !self.runtime.missing.is_empty()
    }

    pub fn ytdlp_needed(&self) -> bool {
        self.ytdlp.check_due || self.ytdlp.missing
    }
}

/// 段階間の一時物。埋め手→読み手の対応は下表のとおり。
/// `runtime_archive/download→checksum・extract` /
/// `manifest+sums/download→checksum・extract` /
/// `remote_tools/download,checksum→install` /
/// `changed/plan初期+download,checksum→extract,install` /
/// `stage_dir/extract→install` /
/// `ytdlp_artifact+tag/download→install`。
/// archive/tagなしは同一版確定で後段SKIPが正規。
#[derive(Debug, Default)]
pub struct BootstrapArtifacts {
    pub runtime_archive: Option<DownloadedFile>,
    pub runtime_manifest: Option<AggregateManifest>,
    pub runtime_sums: Option<std::collections::HashMap<String, String>>,
    pub remote_tools: Option<ToolVersions>,
    pub runtime_stage_dir: Option<PathBuf>,
    pub changed: HashSet<Component>,
    pub ytdlp_current: bool,
    pub ytdlp_tag: Option<String>,
    pub ytdlp_artifact: Option<DownloadedFile>,
}

impl BootstrapArtifacts {
    /// 版比較結果とplan確定済み欠落を合流し、変更集合へ反映する。合流点は1箇所。
    pub fn merge_changed(
        &mut self,
        compared: Vec<Component>,
        missing: &HashSet<Component>,
    ) -> HashSet<Component> {
        let changed: HashSet<Component> = compared
            .into_iter()
            .chain(missing.iter().copied())
            .collect();
        self.changed.extend(changed.iter().copied());
        changed
    }
}

#[derive(Debug)]
pub struct BootstrapContext {
    pub state: crate::core::state::State,
    pub workspace: Workspace,
    pub client: reqwest::Client,
    pub plan: BootstrapPlan,
    pub artifacts: BootstrapArtifacts,
    pub versions: Option<Vec<VersionLine>>,
    pub now: OffsetDateTime,
}

impl BootstrapContext {
    pub fn new(
        state: crate::core::state::State,
        workspace: Workspace,
        client: reqwest::Client,
        plan: BootstrapPlan,
        now: OffsetDateTime,
    ) -> Self {
        // plan 確定時点の missing を変更集合の初期値にする。
        let mut artifacts = BootstrapArtifacts::default();
        artifacts
            .changed
            .extend(plan.runtime.missing.iter().copied());
        Self {
            state,
            workspace,
            client,
            plan,
            artifacts,
            versions: None,
            now,
        }
    }

    pub fn local_tools(&self) -> ToolVersions {
        let state = &self.state;
        ToolVersions {
            node: state.component(Component::Node).installed_version.clone(),
            ffmpeg: state.component(Component::Ffmpeg).installed_version.clone(),
            ffprobe: state
                .component(Component::Ffprobe)
                .installed_version
                .clone(),
        }
    }
}
