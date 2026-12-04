use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::core::layout::RuntimePaths;
use crate::core::output::LineSink;
use crate::infra::process::{emit_lines, yt_dlp_path_env_from};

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
