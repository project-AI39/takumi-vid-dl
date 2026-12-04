use std::path::{Path, PathBuf};

use crate::core::layout::{Platform, RuntimePaths};
use crate::infra::fs_setup::{clear_task_temp, discover, ensure_run_temp, prepare_task_temp};
use crate::infra::paths::task_temp_dir;

fn temp_root(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "takumi-vid-dl-workspace-{}-{}",
        name,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn creates_required_directories() {
    let root = temp_root("ok");
    let workspace = discover(&root, Platform::WindowsX64).expect("workspace should succeed");
    assert!(workspace.root.is_dir());
    assert_eq!(workspace.app_root, root.join(".takumi-vid-dl"));
    assert_eq!(workspace.runtime_root, root.join(".takumi-vid-dl/runtime"));
    assert_eq!(workspace.temp_root, root.join(".takumi-vid-dl/tmp"));
    assert_eq!(
        workspace.state_path,
        root.join(".takumi-vid-dl/bootstrap-state.json")
    );
    assert!(workspace.runtime_root.is_dir());
    assert!(workspace.temp_root.is_dir());
    assert_eq!(
        workspace.run_temp_root.parent(),
        Some(workspace.temp_root.as_path())
    );
    assert_eq!(
        workspace.run_temp_root,
        workspace
            .temp_root
            .join(format!("run-{}", std::process::id()))
    );
    assert_eq!(
        workspace.task_temp_root,
        task_temp_dir(&workspace.temp_root)
    );
    assert!(!workspace.run_temp_root.exists());
    ensure_run_temp(&workspace).expect("run directory");
    assert!(workspace.run_temp_root.is_dir());
    prepare_task_temp(&workspace).expect("task directory");
    assert!(workspace.task_temp_root.is_dir());
    clear_task_temp(&workspace);
    assert!(!workspace.task_temp_root.exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn discover_removes_stale_run_dirs_only() {
    let root = temp_root("stale-runs");
    let workspace = discover(&root, Platform::WindowsX64).expect("workspace should succeed");
    let stale = workspace.temp_root.join("run-4294967294");
    let legacy = workspace.temp_root.join("run-4294967293-123456789");
    let stale_task = workspace.temp_root.join("task-4294967294");
    let live = workspace
        .temp_root
        .join(format!("run-{}", std::process::id()));
    let live_task = task_temp_dir(&workspace.temp_root);
    for dir in [&stale, &legacy, &stale_task, &live, &live_task] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let _ = discover(&root, Platform::WindowsX64).expect("workspace should succeed");
    assert!(!stale.exists());
    assert!(!legacy.exists());
    assert!(!stale_task.exists());
    assert!(live.exists());
    assert!(live_task.exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn migrates_legacy_runtime_and_ytdlp() {
    let root = temp_root("migrate");
    std::fs::create_dir_all(root.join("runtime/node")).unwrap();
    std::fs::write(root.join("runtime/node/node.exe"), b"node").unwrap();
    std::fs::create_dir_all(root.join("yt-dlp")).unwrap();
    std::fs::write(root.join("yt-dlp/yt-dlp.exe"), b"yt").unwrap();

    let workspace = discover(&root, Platform::WindowsX64).expect("migration should succeed");
    assert_eq!(
        std::fs::read(workspace.runtime_root.join("node/node.exe")).unwrap(),
        b"node"
    );
    assert_eq!(
        std::fs::read(workspace.paths.ytdlp_dir.join("yt-dlp.exe")).unwrap(),
        b"yt"
    );
    assert!(!root.join("runtime").exists());
    assert!(!root.join("yt-dlp").exists());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn migration_rejects_existing_target() {
    let root = temp_root("migrate-conflict");
    std::fs::create_dir_all(root.join(".takumi-vid-dl/runtime/node")).unwrap();
    std::fs::write(root.join(".takumi-vid-dl/runtime/node/node.exe"), b"new").unwrap();
    std::fs::create_dir_all(root.join("runtime/node")).unwrap();
    std::fs::write(root.join("runtime/node/node.exe"), b"old").unwrap();

    assert!(discover(&root, Platform::WindowsX64).is_err());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn runtime_paths_cover_all_platforms() {
    let root = Path::new("/app/.takumi-vid-dl/runtime");
    let paths = RuntimePaths::new(root);
    assert_eq!(paths.node_dir, root.join("node"));
    assert_eq!(paths.ffmpeg_dir, root.join("ffmpeg"));
    assert_eq!(paths.ytdlp_dir, root.join("yt-dlp"));
    assert_eq!(paths.manifest_path, root.join("manifest.json"));
    for platform in [
        Platform::WindowsX64,
        Platform::WindowsArm64,
        Platform::LinuxX64,
        Platform::LinuxArm64,
        Platform::MacosX64,
        Platform::MacosArm64,
    ] {
        let exe = paths.ytdlp_exe(platform);
        assert_eq!(exe.parent(), Some(paths.ytdlp_dir.as_path()));
        assert!(!exe.file_name().unwrap().to_string_lossy().is_empty());
    }
}

#[test]
fn fails_for_non_directory_root() {
    let root = temp_root("bad");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let file = root.join("not-a-dir");
    std::fs::write(&file, b"x").unwrap();
    assert!(discover(&file, Platform::LinuxX64).is_err());
    std::fs::remove_dir_all(&root).unwrap();
}
