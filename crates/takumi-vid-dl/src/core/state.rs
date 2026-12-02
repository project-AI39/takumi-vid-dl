use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Component {
    Node,
    Ffmpeg,
    Ffprobe,
    Ytdlp,
}

impl Component {
    pub fn key(self) -> &'static str {
        match self {
            Component::Node => "node",
            Component::Ffmpeg => "ffmpeg",
            Component::Ffprobe => "ffprobe",
            Component::Ytdlp => "ytdlp",
        }
    }

    pub fn all() -> [Component; 4] {
        [
            Component::Node,
            Component::Ffmpeg,
            Component::Ffprobe,
            Component::Ytdlp,
        ]
    }

    pub fn runtime_components() -> [Component; 3] {
        [Component::Node, Component::Ffmpeg, Component::Ffprobe]
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ComponentState {
    pub installed_version: String,
    pub last_checked_at: Option<String>,
    pub last_updated_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    /// Component をキーとする。旧形式 (`{"node":...}` 文字列キー) と wire 互換。
    pub components: BTreeMap<Component, ComponentState>,
}

impl Default for State {
    fn default() -> Self {
        let mut components = BTreeMap::new();
        for component in Component::all() {
            components.insert(component, ComponentState::default());
        }
        Self {
            version: 1,
            components,
        }
    }
}

impl State {
    pub fn component(&self, component: Component) -> &ComponentState {
        self.components
            .get(&component)
            .expect("component state always exists")
    }

    pub fn component_mut(&mut self, component: Component) -> &mut ComponentState {
        self.components
            .get_mut(&component)
            .expect("component state always exists")
    }
}

pub fn check_interval() -> time::Duration {
    time::Duration::DAY
}

fn format_time(value: OffsetDateTime) -> String {
    value
        .format(&Rfc3339)
        .expect("RFC3339 formatting cannot fail")
}

fn parse_time(value: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(value, &Rfc3339).ok()
}

pub fn needs_check(state: &State, component: Component, now: OffsetDateTime) -> bool {
    let Some(last) = state.component(component).last_checked_at.as_deref() else {
        return true;
    };
    let Some(previous) = parse_time(last) else {
        return true;
    };
    now - previous >= check_interval()
}

pub fn mark_checked(state: &mut State, component: Component, now: OffsetDateTime) {
    state.component_mut(component).last_checked_at = Some(format_time(now));
}

pub fn mark_updated(state: &mut State, component: Component, version: &str, now: OffsetDateTime) {
    let target = state.component_mut(component);
    target.installed_version = version.to_string();
    target.last_updated_at = Some(format_time(now));
}
