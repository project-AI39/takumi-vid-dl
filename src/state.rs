use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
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
    pub components: BTreeMap<String, ComponentState>,
}

impl Default for State {
    fn default() -> Self {
        let mut components = BTreeMap::new();
        for component in Component::all() {
            components.insert(component.key().to_string(), ComponentState::default());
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
            .get(component.key())
            .expect("component state always exists")
    }

    pub fn component_mut(&mut self, component: Component) -> &mut ComponentState {
        self.components
            .get_mut(component.key())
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

pub fn load(path: &Path) -> Result<State> {
    if !path.exists() {
        return Ok(State::default());
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read state file: {}", path.display()))?;
    let mut state: State = serde_json::from_str(&text)
        .with_context(|| format!("invalid state file: {}", path.display()))?;
    anyhow::ensure!(
        state.version == 1,
        "unsupported state version: {}",
        state.version
    );
    for component in Component::all() {
        state
            .components
            .entry(component.key().to_string())
            .or_default();
    }
    Ok(state)
}

pub fn save(path: &Path, state: &State) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(state).context("cannot serialize state")?;
    std::fs::write(path, text)
        .with_context(|| format!("cannot write state file: {}", path.display()))?;
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use time::Duration;

    fn temp_file(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-state-{}-{}.json",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn state_default_contains_all_components() {
        let state = State::default();
        for component in Component::all() {
            assert!(state.components.contains_key(component.key()));
        }
    }

    #[test]
    fn state_missing_file_returns_default() {
        let path = temp_file("missing");
        let state = load(&path).unwrap();
        assert_eq!(state.version, 1);
    }

    #[test]
    fn state_save_and_load_roundtrip() {
        let path = temp_file("roundtrip");
        let mut state = State::default();
        mark_updated(
            &mut state,
            Component::Ytdlp,
            "2026.11.24",
            OffsetDateTime::now_utc(),
        );
        save(&path, &state).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(
            loaded.component(Component::Ytdlp).installed_version,
            "2026.11.24"
        );
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn state_gate_within_interval() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        mark_checked(&mut state, Component::Node, now - Duration::hours(23));
        assert!(!needs_check(&state, Component::Node, now));
    }

    #[test]
    fn state_gate_after_interval() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        mark_checked(&mut state, Component::Node, now - Duration::hours(25));
        assert!(needs_check(&state, Component::Node, now));
    }

    #[test]
    fn state_mark_updated_advances_only_target() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        mark_updated(&mut state, Component::Ffmpeg, "9.0.2", now);
        assert!(state.component(Component::Ffmpeg).last_updated_at.is_some());
        assert!(state.component(Component::Node).last_updated_at.is_none());
    }

    #[test]
    fn state_interval_keeps_last_updated_at() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        mark_updated(&mut state, Component::Ytdlp, "old", now - Duration::days(3));
        let before = state.component(Component::Ytdlp).last_updated_at.clone();
        mark_checked(&mut state, Component::Ytdlp, now - Duration::hours(23));
        assert!(!needs_check(&state, Component::Ytdlp, now));
        assert_eq!(state.component(Component::Ytdlp).last_updated_at, before);
    }

    #[test]
    fn state_latest_confirmation_advances_last_updated_at() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        mark_updated(&mut state, Component::Ytdlp, "old", now - Duration::days(3));
        let before = state.component(Component::Ytdlp).last_updated_at.clone();
        mark_updated(&mut state, Component::Ytdlp, "old", now);
        assert_ne!(state.component(Component::Ytdlp).last_updated_at, before);
    }

    #[test]
    fn state_failure_keeps_last_updated_at() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        mark_updated(&mut state, Component::Ytdlp, "old", now - Duration::days(3));
        let before = state.component(Component::Ytdlp).last_updated_at.clone();
        mark_checked(&mut state, Component::Ytdlp, now);
        assert_eq!(state.component(Component::Ytdlp).last_updated_at, before);
        assert_eq!(state.component(Component::Ytdlp).installed_version, "old");
    }
}
