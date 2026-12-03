use super::*;
use crate::core::progress::{ProgressEvent, ResultData, ResultKey};
use crate::core::result::ResultRow;
use std::time::Duration;

fn apply_finished(state: &mut ProgressState, data: ResultData) {
    for row in data.rows {
        state.apply(ProgressEvent::ResultRow { row });
    }
    state.apply(ProgressEvent::Finished {
        elapsed: data.elapsed,
    });
}

fn completed_state() -> ProgressState {
    let mut state = ProgressState::default();
    for (index, (_, status)) in state.stages.iter_mut().enumerate() {
        *status = if index == 5 {
            StageStatus::Skipped
        } else {
            StageStatus::Success
        };
    }
    apply_finished(
        &mut state,
        ResultData {
            rows: vec![
                ResultRow {
                    key: ResultKey::Platform,
                    value: "windows-x64".into(),
                },
                ResultRow {
                    key: ResultKey::RuntimeDirectory,
                    value: "D:\\runtime".into(),
                },
                ResultRow {
                    key: ResultKey::YtdlpDirectory,
                    value: "D:\\runtime\\yt-dlp".into(),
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
        },
    );
    state
}

#[test]
fn strip_ansi_removes_escapes_and_cr() {
    assert_eq!(strip_ansi("\x1b[31mred\x1b[0m\r\nnext"), "red\nnext");
    assert_eq!(strip_ansi("a\x1b]0;title\x07b"), "ab");
}

#[test]
fn strip_ansi_preserves_utf8_and_removes_only_control() {
    assert_eq!(strip_ansi("\x1b[31m日本語\x1b[0m\r\n次"), "日本語\n次");
}

#[test]
fn result_label_distinguishes_four_states() {
    assert_eq!(result_label(0, Some(0)), "OK");
    assert_eq!(result_label(2, Some(0)), "WARN (stderr 2 lines)");
    assert_eq!(result_label(1, Some(2)), "ERROR (exit code 2)");
    assert_eq!(result_label(0, None), "ERROR (no exit code)");
}

#[test]
fn output_writes_log_lines_to_selected_stream_and_counts_stderr() {
    let output = Output::new(Vec::new(), Vec::new());
    for index in 0..12 {
        output.line(&format!("line{index}"), false);
    }
    output.line("\x1b[33mWARNING: x\x1b[0m", true);

    let out = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();
    let err = String::from_utf8(output.err.lock().unwrap().clone()).unwrap();
    assert_eq!(out.lines().count(), 12);
    assert!(out.contains("line0"));
    assert!(out.contains("line11"));
    assert!(!out.contains('\x1b'));
    assert!(err.contains("WARNING: x"));
    assert_eq!(output.stderr_lines(), 1);
}

#[test]
fn output_keeps_utf8_log_line_verbatim() {
    let output = Output::new(Vec::new(), Vec::new());
    output.line("ダウンロード: 動画.webm", false);
    let out = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();
    assert!(out.contains("ダウンロード: 動画.webm"));
}

#[tokio::test]
async fn write_dashboard_matches_render_for_completed_state() {
    let state = completed_state();

    let rendered = {
        let (tx, rx) = watch::channel(state.clone());
        drop(tx);
        let output = Output::new(Vec::new(), Vec::new());
        let mut rx = rx;
        output.render(&mut rx).await.unwrap();
        let bytes = output.out.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    };

    let dashboard = {
        let output = Output::new(Vec::new(), Vec::new());
        output
            .write_dashboard(&state, "2026-12-01 01:52:00", "2026-12-01 01:52:01")
            .unwrap();
        let bytes = output.out.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    };

    let normalize = |text: &str| -> String {
        let mut out = String::with_capacity(text.len());
        for line in text.lines() {
            // タイムスタンプだけを正規化して、抽出前後で同一出力になることを確認する。
            let normalized = if line.contains("started:") || line.contains("finished:") {
                line.split_once(':')
                    .map(|(head, _)| format!("{head}: <T>"))
                    .unwrap_or_else(|| line.to_string())
            } else {
                line.to_string()
            };
            out.push_str(&normalized);
            out.push('\n');
        }
        out
    };

    assert_eq!(normalize(&rendered), normalize(&dashboard));
    assert!(dashboard.is_ascii());
    assert!(dashboard.trim_end().ends_with(&"=".repeat(ASCII_WIDTH)));
}

#[test]
fn write_dashboard_keeps_stderr_label_without_color() {
    let mut state = completed_state();
    state.apply(ProgressEvent::DownloadStarted {
        command: "yt-dlp URL".into(),
    });
    state.apply(ProgressEvent::DownloadFinished {
        label: "WARN (stderr 2 lines)".into(),
    });

    let output = Output::new(Vec::new(), Vec::new());
    output
        .write_dashboard(&state, "2026-12-01 01:52:00", "2026-12-01 01:52:01")
        .unwrap();
    let rendered = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();

    assert!(rendered.contains("WARN (stderr 2 lines)"));
    assert!(!rendered.contains('\x1b'));
    assert!(rendered.contains("--- [ COMMAND ] ---"));
    assert!(rendered.contains("--- [ LOG ] ---"));
    assert!(rendered.contains("--- [ RESULT ] ---"));
}

#[test]
fn write_dashboard_orders_download_sections() {
    let mut state = completed_state();
    state.apply(ProgressEvent::DownloadStarted {
        command: "yt-dlp URL".into(),
    });
    state.apply(ProgressEvent::DownloadFinished { label: "OK".into() });

    let output = Output::new(Vec::new(), Vec::new());
    output
        .write_dashboard(&state, "2026-12-01 01:52:00", "2026-12-01 01:52:01")
        .unwrap();
    let rendered = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();

    let command = rendered.find("--- [ COMMAND ] ---").unwrap();
    let log = rendered.find("--- [ LOG ] ---").unwrap();
    let result = rendered.find("--- [ RESULT ] ---").unwrap();
    assert!(command < log && log < result);
    assert!(rendered.trim_end().ends_with(&"=".repeat(ASCII_WIDTH)));
}

#[tokio::test]
async fn output_render_closes_when_channel_closes() {
    let (tx, rx) = watch::channel(ProgressState::default());
    drop(tx);
    let output = Output::new(Vec::new(), Vec::new());
    let mut rx = rx;
    output.render(&mut rx).await.unwrap();
}

#[tokio::test]
async fn output_render_is_identical_for_both_tty_states() {
    let mut outputs = Vec::new();
    for _ in 0..2 {
        let (tx, rx) = watch::channel(completed_state());
        drop(tx);
        let output = Output::new(Vec::new(), Vec::new());
        let mut rx = rx;
        output.render(&mut rx).await.unwrap();
        outputs.push(String::from_utf8(output.out.lock().unwrap().clone()).unwrap());
    }
    assert_eq!(outputs[0], outputs[1]);
    assert!(!outputs[0].contains('\x1b'));
    assert!(outputs[0].is_ascii());
}

#[tokio::test]
async fn output_render_uses_plain_stage_markers() {
    let mut state = ProgressState::default();
    state.set(Stage::OsDetection, StageStatus::Success);
    state.set(
        Stage::RuntimeDownload,
        StageStatus::Failed("network down".into()),
    );
    state.apply(ProgressEvent::Failed {
        message: "network down".into(),
    });
    state.apply(ProgressEvent::Finished {
        elapsed: Duration::ZERO,
    });
    let (tx, rx) = watch::channel(state);
    drop(tx);
    let output = Output::new(Vec::new(), Vec::new());
    let mut rx = rx;
    output.render(&mut rx).await.unwrap();
    let rendered = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();
    assert!(rendered.contains("[ OK ]"), "{rendered}");
    assert!(rendered.contains("detecting host platform"), "{rendered}");
    assert!(rendered.contains("[ ERROR ]"), "{rendered}");
    assert!(rendered.contains("network down"), "{rendered}");
}

#[tokio::test]
async fn output_render_prints_skipped_and_aborted_stages() {
    let mut state = ProgressState::default();
    state.set(Stage::OsDetection, StageStatus::Success);
    state.set(Stage::RuntimeDownload, StageStatus::Skipped);
    state.set(Stage::RuntimeChecksum, StageStatus::Aborted);
    state.apply(ProgressEvent::Failed {
        message: "network down".into(),
    });
    state.apply(ProgressEvent::Finished {
        elapsed: Duration::ZERO,
    });
    let (tx, rx) = watch::channel(state);
    drop(tx);
    let output = Output::new(Vec::new(), Vec::new());
    let mut rx = rx;
    output.render(&mut rx).await.unwrap();
    let rendered = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();
    assert!(rendered.contains("[ SKIP ]"), "{rendered}");
    assert!(rendered.contains("[ ABORT ]"), "{rendered}");
}

#[tokio::test]
async fn output_render_prints_banner_sections_and_result_in_order() {
    let mut state = completed_state();
    state.apply(ProgressEvent::DownloadStarted {
        command: "yt-dlp URL".into(),
    });
    state.apply(ProgressEvent::DownloadFinished { label: "OK".into() });
    let (tx, rx) = watch::channel(state);
    drop(tx);
    let output = Output::new(Vec::new(), Vec::new());
    let mut rx = rx;
    output.render(&mut rx).await.unwrap();
    let rendered = String::from_utf8(output.out.lock().unwrap().clone()).unwrap();

    assert!(rendered.starts_with("="), "{rendered}");
    let runtime = rendered.find("RUNTIME").unwrap();
    let command = rendered.find("yt-dlp URL").unwrap();
    let result = rendered.find("RESULT").unwrap();
    assert!(runtime < command && command < result, "{rendered}");
    assert!(rendered.contains("finished:"), "{rendered}");
    assert!(rendered.trim_end().ends_with("="), "{rendered}");
    assert!(rendered.is_ascii());
    assert!(rendered.contains("runtime dir"), "{rendered}");
    assert!(rendered.contains("yt-dlp dir"), "{rendered}");
}
