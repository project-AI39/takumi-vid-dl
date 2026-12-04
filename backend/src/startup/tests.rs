use super::*;
use crate::core::layout;
use crate::core::state::{self, Component, State};
use crate::infra::http;
use crate::infra::http::DownloadedFile;
use crate::infra::workspace;
use time::OffsetDateTime;

/// テスト用の workspace を保持し、panic を含む終了時に必ずルートを削除する。
struct TestRoot(Workspace);

impl TestRoot {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "bootstrap-outcome-matrix-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        Self(workspace::discover(&root, layout::detect().unwrap()).unwrap())
    }

    fn workspace(&self) -> &Workspace {
        &self.0
    }
}

impl Drop for TestRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0.root);
    }
}

/// cleanup 検証用に注入する3種類の一時成果物。
#[derive(Clone)]
struct InjectedArtifacts {
    zip: std::path::PathBuf,
    ytdlp: std::path::PathBuf,
    stage_dir: std::path::PathBuf,
}

impl InjectedArtifacts {
    fn new(workspace: &Workspace) -> Self {
        Self {
            zip: workspace.run_temp_root.join("injected-runtime.zip"),
            ytdlp: workspace.run_temp_root.join("injected-yt-dlp.exe"),
            stage_dir: workspace.run_temp_root.join("injected-stage"),
        }
    }

    fn setup(&self) -> impl Fn(&mut BootstrapContext) + '_ {
        let this = self.clone();
        move |ctx| {
            std::fs::create_dir_all(&this.stage_dir).unwrap();
            std::fs::write(&this.zip, b"zip").unwrap();
            std::fs::write(&this.ytdlp, b"exe").unwrap();
            ctx.artifacts.runtime_archive = Some(DownloadedFile {
                path: this.zip.clone(),
                name: "injected-runtime.zip".into(),
                sha256: "00".into(),
            });
            ctx.artifacts.ytdlp_artifact = Some(DownloadedFile {
                path: this.ytdlp.clone(),
                name: "injected-yt-dlp.exe".into(),
                sha256: "00".into(),
            });
            ctx.artifacts.runtime_stage_dir = Some(this.stage_dir.clone());
        }
    }

    fn assert_removed(&self) {
        assert!(!self.zip.exists(), "runtime ZIP must be removed");
        assert!(!self.ytdlp.exists(), "yt-dlp artifact must be removed");
        assert!(!self.stage_dir.exists(), "stage directory must be removed");
        assert!(
            !self.zip.parent().unwrap().exists(),
            "run temporary directory must be removed"
        );
    }
}

#[tokio::test]
async fn cleanup_removes_temporary_artifacts() {
    let root = TestRoot::new("cleanup-direct");
    let workspace = root.workspace();
    let artifacts = InjectedArtifacts::new(workspace);

    let plan = BootstrapPlan::compute(&State::default(), workspace, OffsetDateTime::now_utc());
    let mut ctx = BootstrapContext::new(
        State::default(),
        workspace.clone(),
        http::client(),
        plan,
        OffsetDateTime::now_utc(),
    );
    artifacts.setup()(&mut ctx);
    cleanup(&ctx).await;
    artifacts.assert_removed();
}

#[test]
fn plan_is_computed_from_state_once() {
    let root = TestRoot::new("plan-once");
    let workspace = root.workspace();
    let now = OffsetDateTime::now_utc();
    let mut state = State::default();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    assert!(plan.ytdlp_needed());
    // 時刻だけ進めても欠落がある限り必要のまま。
    for component in Component::all() {
        state::mark_checked(&mut state, component, now);
    }
    let still = BootstrapPlan::compute(&state, workspace, now);
    assert!(still.runtime_needed());
    assert!(still.ytdlp_needed());
    // 配置済みバイナリを用意すれば期限内は不要になる。
    for dir in [&workspace.paths.node_dir, &workspace.paths.ffmpeg_dir] {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::create_dir_all(&workspace.paths.ytdlp_dir).unwrap();
    let suffix = crate::core::layout::RuntimePaths::exe_suffix();
    std::fs::write(workspace.paths.node_dir.join(format!("node{suffix}")), b"x").unwrap();
    std::fs::write(
        workspace.paths.ffmpeg_dir.join(format!("ffmpeg{suffix}")),
        b"x",
    )
    .unwrap();
    std::fs::write(
        workspace.paths.ffmpeg_dir.join(format!("ffprobe{suffix}")),
        b"x",
    )
    .unwrap();
    std::fs::write(workspace.paths.ytdlp_exe(workspace.platform), b"x").unwrap();
    let settled = BootstrapPlan::compute(&state, workspace, now);
    assert!(!settled.runtime_needed());
    assert!(!settled.ytdlp_needed());
}

mod ytdlp_tests {
    use crate::core::layout::Platform;
    use crate::core::verify::sha256_hex;
    use crate::infra::github::{self, Asset, Release};
    use crate::startup::ytdlp::*;
    use std::path::PathBuf;

    fn release() -> Release {
        Release {
            tag_name: "2026.11.24.232653".into(),
            published_at: "2026-11-24T23:32:34Z".into(),
            assets: vec![
                Asset {
                    name: "yt-dlp.exe".into(),
                    browser_download_url: "https://example.test/yt-dlp.exe".into(),
                },
                Asset {
                    name: "yt-dlp_arm64.exe".into(),
                    browser_download_url: "https://example.test/yt-dlp_arm64.exe".into(),
                },
                Asset {
                    name: "SHA2-256SUMS".into(),
                    browser_download_url: "https://example.test/SHA2-256SUMS".into(),
                },
            ],
        }
    }

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-ytdlp-{}-{}",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn ytdlp_selects_asset_by_platform() {
        assert_eq!(
            github::select_asset(&release(), Platform::WindowsX64)
                .unwrap()
                .name,
            "yt-dlp.exe"
        );
    }

    #[test]
    fn ytdlp_rejects_missing_asset() {
        let mut empty = release();
        empty.assets.clear();
        assert!(github::select_asset(&empty, Platform::WindowsX64).is_err());
    }

    #[test]
    fn ytdlp_install_verifies_checksum() {
        let root = temp_root("install");
        std::fs::create_dir_all(&root).unwrap();
        let source = root.join("yt-dlp.exe");
        std::fs::write(&source, b"binary").unwrap();
        let workspace =
            crate::infra::workspace::discover(&root.join("app"), Platform::WindowsX64).unwrap();

        install_from_file(&source, &sha256_hex(b"binary"), "yt-dlp.exe", &workspace).unwrap();
        assert_eq!(
            std::fs::read(workspace.paths.ytdlp_dir.join("yt-dlp.exe")).unwrap(),
            b"binary"
        );
        assert!(
            install_from_file(&source, &sha256_hex(b"other"), "yt-dlp.exe", &workspace).is_err()
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}

mod state_finalize_tests {
    use super::*;
    use crate::core::layout::Platform;
    use crate::core::verify::ToolVersions;
    use crate::infra::workspace::discover;
    use crate::startup::runtime::{finalize_unchanged, install_staged};
    use crate::startup::ytdlp::finalize_current;
    use std::collections::HashSet;
    use time::{Duration, OffsetDateTime};

    fn remote_tools() -> ToolVersions {
        ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.2".into(),
            ffprobe: "9.0.2".into(),
        }
    }

    fn seeded_state(now: OffsetDateTime) -> State {
        let mut state = State::default();
        state::mark_updated(
            &mut state,
            Component::Node,
            "v26.13.1",
            now - Duration::days(3),
        );
        state::mark_updated(
            &mut state,
            Component::Ffmpeg,
            "9.0.2",
            now - Duration::days(3),
        );
        state::mark_updated(
            &mut state,
            Component::Ffprobe,
            "9.0.2",
            now - Duration::days(3),
        );
        state
    }

    #[test]
    fn all_latest_advances_every_runtime_timestamp() {
        let now = OffsetDateTime::now_utc();
        let mut state = seeded_state(now);
        let before = state.component(Component::Node).last_updated_at.clone();

        finalize_unchanged(&mut state, &remote_tools(), &HashSet::new(), now);

        for component in Component::runtime_components() {
            assert_ne!(
                state.component(component).last_updated_at,
                before,
                "{component:?}: last_updated_at must advance"
            );
        }
    }

    #[test]
    fn mixed_change_advances_only_unchanged_timestamps() {
        let now = OffsetDateTime::now_utc();
        let mut state = seeded_state(now);
        let before = state.component(Component::Ffmpeg).last_updated_at.clone();
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();

        finalize_unchanged(&mut state, &remote_tools(), &changed, now);

        assert_eq!(state.component(Component::Ffmpeg).last_updated_at, before);
        assert_ne!(state.component(Component::Node).last_updated_at, before);
        assert_ne!(state.component(Component::Ffprobe).last_updated_at, before);
    }

    #[tokio::test]
    async fn install_staged_marks_only_changed_components() {
        let now = OffsetDateTime::now_utc();
        let root = std::env::temp_dir().join(format!(
            "takumi-vid-dl-install-state-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let workspace = discover(&root, Platform::WindowsX64).unwrap();
        let staged = root.join("staged");
        std::fs::create_dir_all(&staged).unwrap();
        let mut state = State::default();
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();

        install_staged(
            &workspace,
            &staged,
            &changed,
            &remote_tools(),
            &mut state,
            now,
        )
        .await
        .unwrap();

        assert_eq!(state.component(Component::Node).installed_version, "");
        assert_eq!(
            state.component(Component::Ffmpeg).installed_version,
            "9.0.2"
        );
        assert_eq!(state.component(Component::Node).last_updated_at, None);
        assert!(state.component(Component::Ffmpeg).last_updated_at.is_some());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn ytdlp_current_advances_timestamp_without_changing_version() {
        let now = OffsetDateTime::now_utc();
        let mut state = State::default();
        state::mark_updated(&mut state, Component::Ytdlp, "old", now - Duration::days(3));
        let before = state.component(Component::Ytdlp).last_updated_at.clone();

        finalize_current(&mut state, "old", now);

        assert_ne!(state.component(Component::Ytdlp).last_updated_at, before);
        assert_eq!(state.component(Component::Ytdlp).installed_version, "old");
    }
}

#[tokio::test]
async fn missing_runtime_artifacts_fail_checksum_stage() {
    let root = TestRoot::new("missing-runtime-checksum");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::RuntimeChecksum, &plan, &mut ctx, now).await;
    assert!(
        matches!(result, Ok(Outcome::Skipped)),
        "missing archive means metadata-only path, must skip"
    );
    let _ = std::fs::remove_dir_all(&workspace.root);
}

#[tokio::test]
async fn missing_runtime_artifacts_fail_extract_stage() {
    let root = TestRoot::new("missing-runtime-extract");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    ctx.artifacts.changed.insert(Component::Node);
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::RuntimeExtract, &plan, &mut ctx, now).await;
    assert!(result.is_err(), "missing manifest must fail");
    assert!(result.unwrap_err().to_string().contains("missing"));
    let _ = std::fs::remove_dir_all(&workspace.root);
}

#[tokio::test]
async fn missing_runtime_artifacts_fail_install_stage() {
    let root = TestRoot::new("missing-runtime-install");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.runtime_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    ctx.artifacts.changed.insert(Component::Node);
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::RuntimeInstall, &plan, &mut ctx, now).await;
    assert!(result.is_err(), "missing stage dir must fail");
    assert!(result.unwrap_err().to_string().contains("missing"));
    let _ = std::fs::remove_dir_all(&workspace.root);
}

#[tokio::test]
async fn missing_ytdlp_tag_fails_install_stage() {
    let root = TestRoot::new("missing-ytdlp-tag");
    let workspace = root.workspace();
    let state = State::default();
    let now = time::OffsetDateTime::now_utc();
    let plan = BootstrapPlan::compute(&state, workspace, now);
    assert!(plan.ytdlp_needed());
    let mut ctx =
        BootstrapContext::new(state, workspace.clone(), reqwest::Client::new(), plan, now);
    ctx.artifacts.ytdlp_artifact = Some(crate::infra::http::DownloadedFile {
        path: workspace.run_temp_root.join("yt-dlp.exe"),
        name: "yt-dlp.exe".into(),
        sha256: "00".into(),
    });
    let plan = ctx.plan.clone();
    let result = Stage::execute(Stage::YtdlpInstall, &plan, &mut ctx, now).await;
    assert!(result.is_err(), "missing tag must fail");
    assert!(result.unwrap_err().to_string().contains("tag"));
    let _ = std::fs::remove_dir_all(&workspace.root);
}
