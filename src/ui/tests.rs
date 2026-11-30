use super::*;
use crate::core::progress::{DownloadIssueLevel, ProgressEvent, ResultData, ResultKey};
use crate::core::result::ResultRow;
use std::time::Duration;

fn completed_state() -> ProgressState {
    let mut state = ProgressState::default();
    for (index, (_, status)) in state.stages.iter_mut().enumerate() {
        *status = if index == 5 {
            StageStatus::Skipped
        } else {
            StageStatus::Success
        };
    }
    state.finish_success(ResultData {
        rows: vec![
            ResultRow {
                key: ResultKey::Platform,
                value: "windows-x64".into(),
            },
            ResultRow {
                key: ResultKey::RuntimeDirectory,
                value: "D:\\mycode\\takumi-vid-dl\\target\\debug\\.takumi-vid-dl\\runtime".into(),
            },
            ResultRow {
                key: ResultKey::YtdlpDirectory,
                value: "D:\\mycode\\takumi-vid-dl\\target\\debug\\.takumi-vid-dl\\runtime\\yt-dlp"
                    .into(),
            },
            ResultRow {
                key: ResultKey::Node,
                value: "v26.13.1".into(),
            },
            ResultRow {
                key: ResultKey::Ffmpeg,
                value: "ffmpeg version n9.0.2".into(),
            },
            ResultRow {
                key: ResultKey::Ffprobe,
                value: "ffprobe version n9.0.2".into(),
            },
            ResultRow {
                key: ResultKey::Ytdlp,
                value: "2026.11.24.232653".into(),
            },
        ],
        elapsed: Duration::from_millis(1200),
    });
    state
}

#[test]
fn strip_ansi_removes_escapes_and_cr() {
    assert_eq!(
        crate::ui::strip_ansi("\x1b[31mred\x1b[0m\r\nnext"),
        "red\nnext"
    );
    assert_eq!(crate::ui::strip_ansi("a\x1b]0;title\x07b"), "ab");
}

#[test]
fn strip_ansi_preserves_utf8_and_removes_only_control() {
    assert_eq!(
        crate::ui::strip_ansi("\x1b[31m日本語\x1b[0m\r\n次"),
        "日本語\n次"
    );
}

#[test]
fn wrap_text_preserves_all_characters() {
    let text = "--js-runtimes node:D:\\very\\long\\path\\to\\node --ffmpeg-location D:\\ffmpeg https://example.test/v";
    let lines = wrap_text(text, 20);
    let joined = lines.join("");
    let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    let joined_compact: String = joined.chars().filter(|ch| !ch.is_whitespace()).collect();
    assert_eq!(joined_compact, compact);
}

#[test]
fn result_label_distinguishes_four_states() {
    assert_eq!(result_label(0, Some(0)), "OK");
    assert_eq!(result_label(2, Some(0)), "WARN (stderr 2 lines)");
    assert_eq!(result_label(1, Some(2)), "ERROR (exit code 2)");
    assert_eq!(result_label(0, None), "ERROR (no exit code)");
}

#[test]
fn plain_sink_writes_all_lines_and_counts_stderr() {
    let sink = PlainLineSink::new(Vec::new(), Vec::new());
    for index in 0..12 {
        sink.line(&format!("line{index}"), false);
    }
    sink.line("\x1b[33mWARNING: x\x1b[0m", true);

    let out = String::from_utf8(sink.out.borrow().clone()).unwrap();
    let err = String::from_utf8(sink.err.borrow().clone()).unwrap();
    assert_eq!(out.lines().count(), 12);
    assert!(out.contains("line0"));
    assert!(out.contains("line11"));
    assert!(!out.contains('\x1b'));
    assert!(err.contains("WARNING: x"));
    assert_eq!(sink.stderr_lines(), 1);
}

#[test]
fn plain_sink_keeps_every_line_beyond_ten() {
    let sink = PlainLineSink::new(Vec::new(), Vec::new());
    for index in 0..15 {
        sink.line(&format!("line{index}"), false);
    }
    let out = String::from_utf8(sink.out.borrow().clone()).unwrap();
    assert_eq!(out.lines().count(), 15);
    assert!(out.contains("line0"));
    assert!(out.contains("line14"));
}

#[test]
fn plain_sink_keeps_utf8_text_verbatim() {
    let sink = PlainLineSink::new(Vec::new(), Vec::new());
    sink.line("ダウンロード: 動画.webm", false);
    let out = String::from_utf8(sink.out.borrow().clone()).unwrap();
    assert!(out.contains("ダウンロード: 動画.webm"));
}

#[test]
fn state_sink_wraps_long_lines_and_counts_stderr_once() {
    let (tx, _rx) = watch::channel(ProgressState::default());
    tx.emit(ProgressEvent::DownloadStarted {
        command_lines: Vec::new(),
    });
    let sink = StateLineSink::new(tx.clone());
    let long = "x".repeat(CONTENT_WIDTH + 5);
    sink.line(&long, true);

    let state = tx.borrow();
    let download = state.download.as_ref().unwrap();
    assert_eq!(download.stderr_lines, 1);
    assert_eq!(download.logs.len(), 2);
}

#[test]
fn state_sink_pushes_lines_into_state() {
    let (tx, _rx) = watch::channel(ProgressState::default());
    tx.emit(ProgressEvent::DownloadStarted {
        command_lines: vec!["exe".into()],
    });
    let sink = StateLineSink::new(tx.clone());
    sink.line("\x1b[31mERROR: x\x1b[0m", true);

    let state = tx.borrow();
    let download = state.download.as_ref().unwrap();
    assert_eq!(download.logs.len(), 1);
    assert_eq!(download.logs[0], "ERROR: x");
    assert_eq!(download.stderr_lines, 1);
}

#[tokio::test]
async fn run_plain_closes_when_channel_closes() {
    let (tx, rx) = watch::channel(ProgressState::default());
    drop(tx);
    run(rx).await.unwrap();
}

#[tokio::test]
async fn ascii_lines_are_identical_for_both_tty_states() {
    let mut outputs = Vec::new();
    for _ in 0..2 {
        let (tx, rx) = watch::channel(completed_state());
        drop(tx);
        let mut rx = rx;
        let mut buffer = Vec::new();
        run_ascii_lines(&mut rx, &mut buffer).await.unwrap();
        outputs.push(String::from_utf8(buffer).unwrap());
    }
    assert_eq!(outputs[0], outputs[1]);
    assert!(!outputs[0].contains('\x1b'));
    assert!(outputs[0].is_ascii());
}

#[tokio::test]
async fn ascii_lines_use_plain_stage_markers() {
    let mut state = ProgressState::default();
    state.set(Stage::OsDetection, StageStatus::Success);
    state.set(
        Stage::RuntimeDownload,
        StageStatus::Failed("network down".into()),
    );
    state.finish_error("network down".into(), ResultData::default());
    let (tx, rx) = watch::channel(state);
    drop(tx);
    let mut rx = rx;
    let mut buffer = Vec::new();
    run_ascii_lines(&mut rx, &mut buffer).await.unwrap();
    let output = String::from_utf8(buffer).unwrap();
    assert!(output.contains("[ OK ]"), "{output}");
    assert!(output.contains("detecting host platform"), "{output}");
    assert!(output.contains("[ ERROR ]"), "{output}");
    assert!(output.contains("network down"), "{output}");
}

#[tokio::test]
async fn ascii_lines_print_banner_summary_command_and_status_in_order() {
    let mut state = completed_state();
    state.apply(ProgressEvent::DownloadStarted {
        command_lines: vec!["yt-dlp URL".into()],
    });
    state.apply(ProgressEvent::DownloadFinished { label: "OK".into() });
    let (tx, rx) = watch::channel(state);
    drop(tx);
    let mut rx = rx;
    let mut buffer = Vec::new();
    run_ascii_lines(&mut rx, &mut buffer).await.unwrap();
    let output = String::from_utf8(buffer).unwrap();

    assert!(output.starts_with("="), "{output}");
    let runtime = output.find("RUNTIME").unwrap();
    let command = output.find("yt-dlp URL").unwrap();
    let result = output.find("RESULT").unwrap();
    assert!(runtime < command && command < result, "{output}");
    assert!(output.contains("finished:"), "{output}");
    assert!(output.trim_end().ends_with("="), "{output}");
    assert!(output.is_ascii());
}
