use anyhow::Result;
use std::process::Output;
use time::OffsetDateTime;

use crate::core::layout::{
    Platform, RuntimePaths, detect, from_os_arch, runtime_asset, ytdlp_asset,
};
use crate::core::progress::{Completion, ProgressEvent, ProgressState, Stage, StageStatus};
use crate::core::result::{ResultData, ResultKey, ResultRow};
use crate::core::state::{Component, State, mark_checked, mark_updated, needs_check};
use crate::core::verify::{
    AggregateManifest, ToolVersions, compare_components, parse_sha256sums, sha256_hex,
    validate_manifest, verify_hash,
};
use crate::core::versions::{Tool, first_line, process_output, tool_paths};
mod layout_tests {

    use super::*;

    #[test]
    fn maps_all_runtime_platforms() {
        let tag = "runtime-v1.0.0";
        let cases = [
            (Platform::WindowsX64, "runtime-v1.0.0-windows-x64.zip"),
            (Platform::WindowsArm64, "runtime-v1.0.0-windows-arm64.zip"),
            (Platform::LinuxX64, "runtime-v1.0.0-linux-x64.zip"),
            (Platform::LinuxArm64, "runtime-v1.0.0-linux-arm64.zip"),
            (Platform::MacosX64, "runtime-v1.0.0-macos-x64.zip"),
            (Platform::MacosArm64, "runtime-v1.0.0-macos-arm64.zip"),
        ];
        for (platform, expected) in cases {
            assert_eq!(runtime_asset(platform, tag), expected);
        }
    }

    #[test]
    fn maps_all_ytdlp_assets() {
        let cases = [
            (Platform::WindowsX64, "yt-dlp.exe"),
            (Platform::WindowsArm64, "yt-dlp_arm64.exe"),
            (Platform::LinuxX64, "yt-dlp_linux"),
            (Platform::LinuxArm64, "yt-dlp_linux_aarch64"),
            (Platform::MacosX64, "yt-dlp_macos"),
            (Platform::MacosArm64, "yt-dlp_macos"),
        ];
        for (platform, expected) in cases {
            assert_eq!(ytdlp_asset(platform), expected);
        }
    }

    #[test]
    fn detects_current_platform() {
        assert!(detect().is_ok());
    }

    #[test]
    fn rejects_unsupported_platform() {
        assert!(from_os_arch("freebsd", "x86_64").is_err());
        assert!(from_os_arch("windows", "riscv64").is_err());
    }
}

mod state_tests {

    use super::*;
    use crate::infra::state_store::{load, save};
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
            assert!(state.components.contains_key(&component));
        }
    }

    #[test]
    fn state_legacy_string_keys_still_load() {
        // 旧形式 (文字列キー) の state ファイルが読めること。
        let path = temp_file("legacy");
        std::fs::write(
            &path,
            r#"{"version":1,"components":{"node":{"installed_version":"v1","last_checked_at":null,"last_updated_at":null},"ffmpeg":{"installed_version":"","last_checked_at":null,"last_updated_at":null},"ffprobe":{"installed_version":"","last_checked_at":null,"last_updated_at":null},"ytdlp":{"installed_version":"2026.11.24","last_checked_at":null,"last_updated_at":null}}}"#,
        )
        .unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.component(Component::Node).installed_version, "v1");
        assert_eq!(
            loaded.component(Component::Ytdlp).installed_version,
            "2026.11.24"
        );
        let _ = std::fs::remove_file(&path);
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

mod verify_tests {
    use crate::core::state::Component;

    use super::*;

    #[test]
    fn computes_known_sha256() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parses_checksum_lines() {
        let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  a.zip\n\
                        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  b.zip\n";
        let sums = parse_sha256sums(text).unwrap();
        assert_eq!(sums.get("a.zip").unwrap(), &"a".repeat(64));
        assert_eq!(sums.get("b.zip").unwrap(), &"b".repeat(64));
    }

    #[test]
    fn rejects_bad_checksum_lines() {
        assert!(parse_sha256sums("abc  a.zip").is_err());
        assert!(parse_sha256sums("").is_err());
    }

    #[test]
    fn verifies_hash_and_detects_tampering() {
        let expected = sha256_hex(b"payload");
        assert!(verify_hash(b"payload", &expected).is_ok());
        assert!(verify_hash(b"tampered", &expected).is_err());
    }

    fn manifest_json(sha256: &str, size: usize) -> String {
        format!(
            r#"{{
                  "platforms": {{
                    "windows-x64": {{
                      "archive": "runtime-v1.0.0-windows-x64.zip",
                      "size_bytes": {size},
                      "sha256": "{sha256}",
                      "runtime_manifest_sha256": "abc",
                      "tools": {{ "node": "v26.13.1", "ffmpeg": "9.0.2", "ffprobe": "9.0.2" }}
                    }}
                  }}
                }}"#
        )
    }

    #[test]
    fn validates_manifest_success_and_failure() {
        let bytes = b"payload";
        let sha = sha256_hex(bytes);
        let manifest: AggregateManifest =
            serde_json::from_str(&manifest_json(&sha, bytes.len())).unwrap();
        let tools = validate_manifest(&manifest, "windows-x64", bytes).unwrap();
        assert_eq!(tools.node, "v26.13.1");

        let bad: AggregateManifest =
            serde_json::from_str(&manifest_json(&"0".repeat(64), bytes.len())).unwrap();
        assert!(validate_manifest(&bad, "windows-x64", bytes).is_err());
    }

    #[test]
    fn verify_only_ffmpeg_needs_update() {
        let local = ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.1".into(),
            ffprobe: "9.0.2".into(),
        };
        let remote = ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.2".into(),
            ffprobe: "9.0.2".into(),
        };
        assert_eq!(compare_components(&local, &remote), vec![Component::Ffmpeg]);
    }

    #[test]
    fn verify_all_components_current() {
        let tools = ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.2".into(),
            ffprobe: "9.0.2".into(),
        };
        assert!(compare_components(&tools, &tools).is_empty());
    }
}

mod versions_tests {

    use super::*;
    use anyhow::Context;
    use std::path::Path;
    use std::process::Command as StdCommand;

    fn run_version_with<F>(tool: Tool, path: &Path, runner: F) -> Result<String>
    where
        F: FnOnce(&Path, &[&str]) -> Result<Output>,
    {
        let output = runner(path, tool.args())
            .with_context(|| format!("failed to execute {}", tool.name()))?;
        process_output(tool, output)
    }

    fn status(success: bool) -> std::process::ExitStatus {
        if cfg!(windows) {
            StdCommand::new("cmd")
                .args(["/C", if success { "exit 0" } else { "exit 1" }])
                .status()
                .unwrap()
        } else {
            StdCommand::new("sh")
                .args(["-c", if success { "exit 0" } else { "exit 1" }])
                .status()
                .unwrap()
        }
    }

    fn output(stdout: &str, success: bool) -> Output {
        Output {
            status: status(success),
            stdout: stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
        }
    }

    #[test]
    fn versions_maps_four_tool_paths() {
        // `exe_suffix` はコンパイル対象OSに依存する（Windowsのみ `.exe`）。
        let suffix = RuntimePaths::exe_suffix();
        let paths = tool_paths(&RuntimePaths::new(Path::new("root")), Platform::WindowsX64);
        assert_eq!(paths.len(), 4);
        assert_eq!(paths[0].0, Tool::Node);
        assert_eq!(paths[0].1, Path::new(&format!("root/node/node{suffix}")));
        assert_eq!(
            paths[1].1,
            Path::new(&format!("root/ffmpeg/ffmpeg{suffix}"))
        );
        assert_eq!(
            paths[2].1,
            Path::new(&format!("root/ffmpeg/ffprobe{suffix}"))
        );
        assert_eq!(paths[3].1, Path::new("root/yt-dlp/yt-dlp.exe"));
    }

    #[test]
    fn versions_extracts_first_line_for_ffmpeg() {
        let text = run_version_with(Tool::Ffmpeg, Path::new("ffmpeg"), |_, _| {
            Ok(output("ffmpeg version 9.0.2\nconfiguration: lots\n", true))
        })
        .unwrap();
        assert_eq!(text, "ffmpeg version 9.0.2");
    }

    #[test]
    fn versions_keeps_node_version_line() {
        let text = run_version_with(Tool::Node, Path::new("node"), |_, _| {
            Ok(output("v26.13.1\n", true))
        })
        .unwrap();
        assert_eq!(text, "v26.13.1");
    }

    #[test]
    fn versions_keeps_ytdlp_version_line() {
        let text = run_version_with(Tool::Ytdlp, Path::new("yt-dlp"), |_, _| {
            Ok(output("2026.11.24.232653\n", true))
        })
        .unwrap();
        assert_eq!(text, "2026.11.24.232653");
    }

    #[test]
    fn versions_reports_failure_with_tool_name() {
        let error = run_version_with(Tool::Ffprobe, Path::new("ffprobe"), |_, _| {
            Ok(output("", false))
        })
        .unwrap_err();
        assert!(error.to_string().contains("ffprobe"));
    }

    #[test]
    fn versions_first_line_handles_crlf() {
        assert_eq!(first_line("2026.11.24\r\n", true), "2026.11.24");
        assert_eq!(first_line("a\r\nb\r\n", false), "a");
    }
}

mod progress_tests {

    use super::*;
    use crate::core::state::Component;
    use crate::startup::BootstrapContext;
    use std::time::Duration;

    fn resolved(state: &ProgressState) -> usize {
        state
            .stages
            .iter()
            .filter(|(_, status)| matches!(status, StageStatus::Success | StageStatus::Skipped))
            .count()
    }

    fn skipped(state: &ProgressState) -> usize {
        state
            .stages
            .iter()
            .filter(|(_, status)| matches!(status, StageStatus::Skipped))
            .count()
    }

    fn apply_success(state: &mut ProgressState, data: ResultData) {
        for row in data.rows {
            state.apply(ProgressEvent::ResultRow { row });
        }
        state.apply(ProgressEvent::Finished {
            elapsed: data.elapsed,
        });
    }

    fn apply_failure(state: &mut ProgressState, message: &str, data: ResultData) {
        state.apply(ProgressEvent::Failed {
            message: message.into(),
        });
        apply_success(state, data);
    }

    #[test]
    fn result_keys_keep_display_labels() {
        assert_eq!(ResultKey::Platform.label(), "platform");
        assert_eq!(ResultKey::RuntimeDirectory.label(), "runtime dir");
        assert_eq!(ResultKey::YtdlpDirectory.label(), "yt-dlp dir");
        assert_eq!(ResultKey::Node.label(), "Node.js");
        assert_eq!(ResultKey::Ffmpeg.label(), "FFmpeg");
        assert_eq!(ResultKey::Ffprobe.label(), "ffprobe");
        assert_eq!(ResultKey::Ytdlp.label(), "yt-dlp");
    }

    #[test]
    fn result_row_drops_copyright_only_for_ffmpeg_family() {
        let row = ResultRow {
            key: ResultKey::Ffmpeg,
            value: "ffmpeg version 9.0.2 Copyright (c) 2000-2026".into(),
        };
        assert_eq!(row.display_value(), "ffmpeg version 9.0.2");
        assert_eq!(row.key.label(), "FFmpeg");
        let node = ResultRow {
            key: ResultKey::Node,
            value: "v26.13.1".into(),
        };
        assert_eq!(node.display_value(), "v26.13.1");
        assert_eq!(node.key.label(), "Node.js");
    }

    #[test]
    fn apply_runs_start_then_terminal_and_keeps_partial_result() {
        let mut state = ProgressState::default();
        state.apply(ProgressEvent::StepStarted {
            step: Stage::OsDetection,
        });
        assert_eq!(state.stages[0].1, StageStatus::Running);
        state.apply(ProgressEvent::StepCompleted {
            step: Stage::OsDetection,
            completion: Completion::Success,
        });
        assert_eq!(state.stages[0].1, StageStatus::Success);
        state.apply(ProgressEvent::StepStarted {
            step: Stage::RuntimeDownload,
        });
        state.apply(ProgressEvent::StepCompleted {
            step: Stage::RuntimeDownload,
            completion: Completion::Failed("boom".into()),
        });
        state.apply(ProgressEvent::StepCompleted {
            step: Stage::RuntimeChecksum,
            completion: Completion::Aborted,
        });
        state.apply(ProgressEvent::ResultRow {
            row: ResultRow {
                key: ResultKey::Platform,
                value: "windows-x64".into(),
            },
        });
        state.apply(ProgressEvent::Failed {
            message: "boom".into(),
        });
        state.apply(ProgressEvent::Finished {
            elapsed: Duration::from_millis(5),
        });
        assert!(state.finished);
        assert_eq!(state.error.as_deref(), Some("boom"));
        assert_eq!(state.result.as_ref().unwrap().rows.len(), 1);
        assert_eq!(state.stages[2].1, StageStatus::Aborted);
    }

    #[test]
    fn stage_all_has_eight_stages_including_install() {
        assert_eq!(Stage::ALL.len(), 8);
        assert!(Stage::ALL.contains(&Stage::YtdlpInstall));
        assert_eq!(Stage::YtdlpInstall.label(), "yt-dlp install");
    }

    #[test]
    fn initial_state_has_all_stages_pending() {
        let state = ProgressState::default();
        assert_eq!(state.stages.len(), 8);
        assert!(
            state
                .stages
                .iter()
                .all(|(_, status)| *status == StageStatus::Pending)
        );
        assert_eq!(resolved(&state), 0);
    }

    #[test]
    fn set_changes_one_stage_once() {
        let mut state = ProgressState::default();
        state.set(Stage::RuntimeDownload, StageStatus::Running);
        assert_eq!(state.stages[1].1, StageStatus::Running);
        state.set(Stage::RuntimeDownload, StageStatus::Success);
        assert_eq!(state.stages[1].1, StageStatus::Success);
        assert_eq!(state.stages[2].1, StageStatus::Pending);
    }

    #[test]
    fn finish_keeps_result_and_error_separate() {
        let mut state = ProgressState::default();
        let result = ResultData {
            rows: vec![ResultRow {
                key: ResultKey::Platform,
                value: "windows-x64".into(),
            }],
            elapsed: Duration::from_millis(1200),
        };
        apply_success(&mut state, result);
        assert!(state.finished);
        assert!(state.result.is_some());
        assert!(state.error.is_none());

        let mut failed = ProgressState::default();
        apply_failure(
            &mut failed,
            "boom",
            ResultData {
                rows: vec![ResultRow {
                    key: ResultKey::Platform,
                    value: "windows-x64".into(),
                }],
                elapsed: Duration::from_millis(10),
            },
        );
        assert!(failed.finished);
        assert!(failed.error.is_some());
        assert_eq!(failed.result.as_ref().unwrap().rows.len(), 1);
    }

    #[test]
    fn context_slots_carry_stage_outputs() {
        let workspace = crate::infra::fs_setup::discover(
            &std::env::temp_dir().join(format!("progress-ctx-{}", std::process::id())),
            crate::core::layout::detect().unwrap(),
        )
        .unwrap();
        let plan = crate::startup::BootstrapPlan::compute(
            &crate::core::state::State::default(),
            &workspace,
            time::OffsetDateTime::now_utc(),
        );
        let mut ctx = BootstrapContext::new(
            crate::core::state::State::default(),
            workspace,
            reqwest::Client::new(),
            plan,
            time::OffsetDateTime::now_utc(),
        );
        assert!(ctx.artifacts.runtime_archive.is_none());
        assert!(ctx.artifacts.runtime_manifest.is_none());
        // fresh workspace は欠落ありのため plan 由来の初期値が入る。
        assert_eq!(ctx.artifacts.changed, ctx.plan.runtime.missing);
        assert!(ctx.artifacts.ytdlp_artifact.is_none());
        assert!(ctx.versions.is_none());

        ctx.artifacts.changed.insert(Component::Node);
        ctx.versions = Some(vec![crate::core::versions::VersionLine {
            tool: crate::core::versions::Tool::Node,
            text: "v26.13.1".into(),
        }]);

        assert!(ctx.artifacts.changed.contains(&Component::Node));
        assert_eq!(ctx.versions.as_ref().unwrap()[0].text, "v26.13.1");
        std::fs::remove_dir_all(&ctx.workspace.root).unwrap();
    }

    #[test]
    fn counts_include_skipped_and_failed() {
        let mut state = ProgressState::default();
        state.set(Stage::OsDetection, StageStatus::Success);
        state.set(Stage::RuntimeDownload, StageStatus::Skipped);
        state.set(Stage::RuntimeChecksum, StageStatus::Skipped);
        state.set(Stage::YtdlpDownload, StageStatus::Failed("x".into()));
        assert_eq!(resolved(&state), 3);
        assert_eq!(skipped(&state), 2);
        assert!(
            state
                .stages
                .iter()
                .any(|(_, status)| matches!(status, StageStatus::Failed(_)))
        );
    }

    #[test]
    fn aborted_stages_are_not_counted() {
        let mut state = ProgressState::default();
        state.set(Stage::OsDetection, StageStatus::Success);
        let pending: Vec<Stage> = state
            .stages
            .iter()
            .filter(|(_, status)| *status == StageStatus::Pending)
            .map(|(stage, _)| *stage)
            .collect();
        for stage in pending {
            state.apply(ProgressEvent::StepCompleted {
                step: stage,
                completion: Completion::Aborted,
            });
        }
        assert_eq!(resolved(&state), 1);
        assert_eq!(state.stages[1].1, StageStatus::Aborted);
        assert!(
            state
                .stages
                .iter()
                .all(|(_, status)| *status != StageStatus::Pending)
        );
    }

    #[test]
    fn download_event_shapes_follow_command_result_order() {
        let events = [
            ProgressEvent::DownloadStarted {
                command: "exe".into(),
            },
            ProgressEvent::DownloadFinished { label: "OK".into() },
        ];
        assert_eq!(events.len(), 2);
        assert!(matches!(
            &events[0],
            ProgressEvent::DownloadStarted { command } if command == "exe"
        ));
        assert!(matches!(
            &events[1],
            ProgressEvent::DownloadFinished { label } if label == "OK"
        ));
    }

    #[test]
    fn download_events_keep_command_and_result() {
        let mut state = ProgressState::default();
        state.apply(ProgressEvent::DownloadStarted {
            command: "exe --encoding utf-8".into(),
        });
        let display = state.download.as_ref().unwrap();
        assert_eq!(display.command, "exe --encoding utf-8");
        assert!(display.result.is_none());

        state.apply(ProgressEvent::DownloadFinished { label: "OK".into() });
        assert_eq!(
            state.download.as_ref().unwrap().result.as_deref(),
            Some("OK")
        );
    }

    #[test]
    fn download_finished_without_start_is_ignored() {
        let mut state = ProgressState::default();
        state.apply(ProgressEvent::DownloadFinished { label: "OK".into() });
        assert!(state.download.is_none());
    }
}
