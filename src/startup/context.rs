use std::collections::HashSet;
use std::path::PathBuf;

use time::OffsetDateTime;

use crate::core::state::{self, Component};
use crate::core::verify::{AggregateManifest, ToolVersions};
use crate::core::versions::VersionLine;
use crate::infra::http::DownloadedFile;
use crate::infra::workspace::Workspace;

#[derive(Clone, Debug)]
pub struct BootstrapPlan {
    pub runtime_needed: bool,
    pub ytdlp_needed: bool,
}

impl BootstrapPlan {
    pub fn compute(state: &crate::core::state::State, now: OffsetDateTime) -> Self {
        let runtime_needed = Component::runtime_components()
            .iter()
            .any(|component| state::needs_check(state, *component, now));
        let ytdlp_needed = state::needs_check(state, Component::Ytdlp, now);
        Self {
            runtime_needed,
            ytdlp_needed,
        }
    }
}

#[derive(Debug)]
pub struct BootstrapContext {
    pub state: crate::core::state::State,
    pub workspace: Workspace,
    pub client: reqwest::Client,
    pub runtime_archive: Option<DownloadedFile>,
    pub runtime_manifest: Option<AggregateManifest>,
    pub runtime_sums: Option<std::collections::HashMap<String, String>>,
    pub remote_tools: Option<ToolVersions>,
    pub runtime_stage_dir: Option<PathBuf>,
    pub changed: HashSet<Component>,
    pub ytdlp_current: bool,
    pub ytdlp_tag: Option<String>,
    pub ytdlp_artifact: Option<DownloadedFile>,
    pub versions: Option<Vec<VersionLine>>,
    pub plan: BootstrapPlan,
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
        Self {
            state,
            workspace,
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
            plan,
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
