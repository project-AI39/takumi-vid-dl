use std::collections::HashSet;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::core::layout::{Platform, RuntimePaths};
use crate::core::state::Component;
use crate::infra::fs_setup::discover;
use crate::infra::http::{
    FetchError, client, download_bytes, download_to_file, fetch_with_retry, is_retryable,
};
use crate::infra::install::{extract_runtime, install_atomic};
use crate::infra::paths::task_temp_dir;
mod http_tests {

    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn classifies_retryable_statuses() {
        assert!(is_retryable(403));
        assert!(is_retryable(429));
        assert!(is_retryable(500));
        assert!(is_retryable(503));
        assert!(!is_retryable(200));
        assert!(!is_retryable(404));
    }

    #[tokio::test]
    async fn retry_succeeds_after_transient_failures() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        let value = fetch_with_retry(3, Duration::from_millis(1), || {
            let count = counter.fetch_add(1, Ordering::SeqCst);
            async move {
                if count < 2 {
                    Err(FetchError::Retryable {
                        status: 503,
                        retry_after: None,
                    })
                } else {
                    Ok(count)
                }
            }
        })
        .await
        .unwrap();
        assert_eq!(value, 2);
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn retry_stops_at_limit() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        let result = fetch_with_retry::<(), _, _>(3, Duration::from_millis(1), || {
            counter.fetch_add(1, Ordering::SeqCst);
            async {
                Err(FetchError::Retryable {
                    status: 429,
                    retry_after: None,
                })
            }
        })
        .await;
        assert!(result.is_err());
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn retry_does_not_retry_fatal_errors() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        let result = fetch_with_retry::<(), _, _>(3, Duration::from_millis(1), || {
            counter.fetch_add(1, Ordering::SeqCst);
            async { Err(FetchError::Fatal("bad error".into())) }
        })
        .await;
        assert!(result.is_err());
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn streams_bytes_and_computes_hash() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0u8; 1024];
            let _ = socket.read(&mut request).await.unwrap();
            let header = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n";
            socket.write_all(header).await.unwrap();
            socket.write_all(b"hello").await.unwrap();
        });

        let dir = std::env::temp_dir().join(format!("http-test-{}", std::process::id()));
        let artifact = download_to_file(
            &format!("http://{addr}/asset"),
            &client(),
            &dir,
            "asset.bin",
        )
        .await
        .unwrap();
        server.await.unwrap();

        assert_eq!(std::fs::read(&artifact.path).unwrap(), b"hello");
        assert_eq!(artifact.sha256, crate::core::verify::sha256_hex(b"hello"));
        assert_eq!(artifact.name, "asset.bin");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn downloads_small_text_into_memory() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0u8; 1024];
            let _ = socket.read(&mut request).await.unwrap();
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                .await
                .unwrap();
        });

        let bytes = download_bytes(&format!("http://{addr}/sums"), &client())
            .await
            .unwrap();
        server.await.unwrap();
        assert_eq!(bytes, b"ok");
    }
}

mod install_tests {

    use super::*;
    use std::fs::OpenOptions;
    use std::io::Cursor;
    use std::path::PathBuf;
    use std::time::{Duration, UNIX_EPOCH};
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    fn make_zip(entries: &[(String, &[u8])]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            writer
                .start_file(name.as_str(), SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-archive-{}-{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        path
    }

    fn write_zip(root: &Path, entries: &[(String, &[u8])]) -> PathBuf {
        fs::create_dir_all(root).unwrap();
        let path = root.join("source.zip");
        fs::write(&path, make_zip(entries)).unwrap();
        path
    }

    #[test]
    fn archive_extracts_only_changed_components() {
        let root = temp_root("extract");
        let zip = write_zip(
            &root,
            &[
                (RuntimePaths::MANIFEST.to_string(), b"{}"),
                (format!("{}/node.exe", RuntimePaths::NODE), b"node"),
                (format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG), b"ffmpeg"),
                (format!("{}/ffprobe.exe", RuntimePaths::FFMPEG), b"ffprobe"),
            ],
        );
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();
        extract_runtime(&zip, &root, &changed).unwrap();
        assert!(
            root.join(format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG))
                .is_file()
        );
        assert!(
            !root
                .join(format!("{}/node.exe", RuntimePaths::NODE))
                .exists()
        );
        assert!(
            !root
                .join(format!("{}/ffprobe.exe", RuntimePaths::FFMPEG))
                .exists()
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn archive_rejects_paths_outside_runtime() {
        let root = temp_root("bad-path");
        let zip = write_zip(
            &root,
            &[
                (RuntimePaths::MANIFEST.to_string(), b"{}"),
                ("../evil.txt".to_string(), b"bad"),
            ],
        );
        let changed = HashSet::new();
        assert!(extract_runtime(&zip, &root, &changed).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn archive_preserves_unchanged_file_mtime() {
        let root = temp_root("mtime");
        let destination = root.join("runtime");
        fs::create_dir_all(destination.join("node")).unwrap();
        fs::create_dir_all(destination.join("ffmpeg")).unwrap();
        fs::write(destination.join("node/node.exe"), b"old-node").unwrap();
        fs::write(destination.join("ffmpeg/ffmpeg.exe"), b"old-ffmpeg").unwrap();
        let old = UNIX_EPOCH + Duration::from_secs(1_000);
        OpenOptions::new()
            .write(true)
            .open(destination.join("node/node.exe"))
            .unwrap()
            .set_modified(old)
            .unwrap();

        let temp = root.join("staged");
        fs::create_dir_all(temp.join(format!("{}/ffmpeg", RuntimePaths::FFMPEG))).unwrap();
        fs::write(
            temp.join(format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG)),
            b"new-ffmpeg",
        )
        .unwrap();
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();
        let run_temp = root.join("run");
        fs::create_dir_all(&run_temp).unwrap();
        install_atomic(&temp, &root, &run_temp, &changed).unwrap();
        assert_eq!(fs::read_dir(&run_temp).unwrap().count(), 0);

        assert_eq!(
            fs::read(destination.join("ffmpeg/ffmpeg.exe")).unwrap(),
            b"new-ffmpeg"
        );
        assert_eq!(
            File::open(destination.join("node/node.exe"))
                .unwrap()
                .metadata()
                .unwrap()
                .modified()
                .unwrap(),
            old
        );
        fs::remove_dir_all(&root).unwrap();
    }
}

mod workspace_tests {

    use super::*;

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
        workspace.ensure_run_temp().expect("run directory");
        assert!(workspace.run_temp_root.is_dir());
        workspace.prepare_task_temp().expect("task directory");
        assert!(workspace.task_temp_root.is_dir());
        workspace.clear_task_temp();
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
}

mod process_tests {

    use super::*;
    use crate::core::output::LineSink;
    use crate::infra::process::{emit_lines, yt_dlp_path_env_from};
    use std::ffi::OsStr;
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingLines(Mutex<Vec<(String, bool)>>);

    impl LineSink for RecordingLines {
        fn line(&self, text: &str, stderr: bool) {
            self.0.lock().unwrap().push((text.to_string(), stderr));
        }
    }

    #[test]
    fn path_env_puts_ffmpeg_first_and_keeps_existing() {
        let runtime = RuntimePaths::new(Path::new("/app/.takumi-vid-dl/runtime"));
        let env = yt_dlp_path_env_from(&runtime, Some(OsStr::new("one"))).unwrap();
        let dirs: Vec<PathBuf> = std::env::split_paths(&env).collect();
        assert_eq!(dirs.first(), Some(&runtime.ffmpeg_dir));
        assert!(dirs.iter().skip(1).any(|dir| dir == Path::new("one")));
    }

    #[tokio::test]
    async fn emit_lines_records_normalized_lines_with_stream() {
        let sink = RecordingLines::default();
        let stdout = b"a\rb\r\nc\nd";
        let stderr = b"e\r";

        emit_lines(&stdout[..], &sink, false).await.unwrap();
        emit_lines(&stderr[..], &sink, true).await.unwrap();

        let lines = sink.0.lock().unwrap();
        assert_eq!(
            *lines,
            vec![
                ("a".to_string(), false),
                ("b".to_string(), false),
                ("c".to_string(), false),
                ("d".to_string(), false),
                ("e".to_string(), true),
            ]
        );
        for (text, _) in lines.iter() {
            assert!(!text.contains('\r'));
            assert!(!text.contains('\u{1b}'));
        }
    }
}
