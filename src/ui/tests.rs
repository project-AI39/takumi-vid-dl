use super::*;
use crate::core::progress::{DownloadIssueLevel, ProgressEvent, ResultData, ResultKey};
use crate::core::result::ResultRow;
use crate::ui::render::{
    panel_height, panel_height_with_download, CONTENT_WIDTH, SPINNER, VERSION,
};
use std::time::Duration;

fn strip_ansi(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            while let Some(&next) = chars.peek() {
                chars.next();
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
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
                key: ResultKey::Node,
                value: "v26.13.1".into(),
            },
            ResultRow {
                key: ResultKey::Ffmpeg,
                value: "ffmpeg version n9.0.2-982-g836df4e858-20261126 Copyright".into(),
            },
            ResultRow {
                key: ResultKey::Ffprobe,
                value: "ffprobe version n9.0.2-982-g836df4e858-20261126 Copyright".into(),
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

fn download_state() -> ProgressState {
    let mut state = completed_state();
    state.apply(ProgressEvent::DownloadStarted {
        command_lines: vec![
            "exe --js-runtimes node:...".into(),
            "--encoding utf-8 URL".into(),
        ],
    });
    for index in 0..12 {
        state.apply(ProgressEvent::DownloadLine {
            text: format!("line{index}"),
            stderr: false,
        });
    }
    state.apply(ProgressEvent::DownloadIssue {
        text: "WARNING: test warning".into(),
        level: DownloadIssueLevel::Warning,
    });
    state.apply(ProgressEvent::DownloadIssue {
        text: "ERROR: test error".into(),
        level: DownloadIssueLevel::Error,
    });
    state.apply(ProgressEvent::DownloadFinished {
        label: "正常".into(),
    });
    state
}

fn failed_state() -> ProgressState {
    let mut state = ProgressState::default();
    state.set(Stage::OsDetection, StageStatus::Success);
    state.set(
        Stage::RuntimeDownload,
        StageStatus::Failed("network down".into()),
    );
    state.abort_pending();
    state.finish_error(
        "network down".into(),
        ResultData {
            rows: vec![ResultRow {
                key: ResultKey::Platform,
                value: "windows-x64".into(),
            }],
            elapsed: Duration::from_millis(900),
        },
    );
    state
}

#[test]
fn failure_panel_shows_halt_and_partial_result() {
    let text = strip_ansi(&render_panel(&failed_state(), 0).join("\n"));
    assert!(text.contains("✗"));
    assert!(text.contains("network down"));
    assert!(text.contains("halt"));
    assert!(text.contains("FAILED"));
    assert!(text.contains("Platform"));
    assert!(text.contains("windows-x64"));
    assert!(text.contains("1/8 stages"));
    assert!(!text.contains("wait"));
}

#[test]
fn panel_has_double_border_banner_and_braille_spinner() {
    let mut state = ProgressState::default();
    state.set(Stage::RuntimeDownload, StageStatus::Running);
    let lines = render_panel(&state, 0);
    let text = strip_ansi(&lines.join("\n"));
    assert_eq!(lines.len(), panel_height(0, false) as usize);
    assert!(text.contains("╔"));
    assert!(text.contains("╝"));
    assert!(text.contains("TAKUMI VID DL"));
    assert!(text.contains("Runtime download"));
    assert!(SPINNER.iter().any(|frame| text.contains(frame)));
    assert!(!text.contains("Result"));
    assert!(!text.contains("Summary"));
}

#[test]
fn panel_height_grows_with_result_and_summary() {
    assert_eq!(panel_height(0, false), 12);
    assert_eq!(panel_height(6, true), 21);
}

#[test]
fn unified_panel_has_progress_result_and_summary() {
    let lines = render_panel(&completed_state(), 0);
    let text = strip_ansi(&lines.join("\n"));
    assert_eq!(lines.len(), panel_height(6, true) as usize);
    for expected in [
        "Bootstrap",
        "Runtime",
        "Status",
        "Platform",
        "Runtime",
        "Node.js",
        "FFmpeg",
        "ffprobe",
        "yt-dlp",
        "windows-x64",
        "2026.11.24.232653",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
}

#[test]
fn dashboard_has_banner_summary_and_status_badges() {
    let text = strip_ansi(&render_panel(&completed_state(), 0).join("\n"));
    assert!(text.contains("portable video downloader"));
    assert!(text.contains(VERSION));
    assert!(text.contains("READY"));
    assert!(text.contains("8/8 stages"));
    assert!(text.contains("1 skipped"));
    assert!(text.contains("elapsed 1.2s"));
    assert_eq!(text.matches("done").count(), 7);
}

#[test]
fn whole_panel_has_unified_background() {
    let lines = render_panel(&completed_state(), 0);
    let background = format!("\x1b[48;2;{};{};{}m", 16, 18, 28);
    for (y, line) in lines.iter().enumerate() {
        assert!(line.contains(&background), "line {y} lacks background");
    }
}

#[test]
fn ansi_escapes_are_sgr_only() {
    let text = render_panel(&completed_state(), 0).join("\n");
    assert!(!text.contains("\x1b[2J"));
    assert!(!text.contains("\x1b[H"));
    let mut rest = text.as_str();
    while let Some(index) = rest.find('\u{1b}') {
        rest = &rest[index + 1..];
        let end = rest
            .find(|c: char| c.is_ascii_alphabetic())
            .expect("SGR terminator");
        assert_eq!(rest.as_bytes()[end], b'm');
        rest = &rest[end + 1..];
    }
}

#[test]
fn panel_writer_redraws_only_previous_panel_height() {
    let mut buffer = Vec::new();
    write!(buffer, "prompt line\n").unwrap();
    {
        let mut writer = PanelWriter::new(&mut buffer);
        writer
            .draw(&render_panel(&ProgressState::default(), 0))
            .unwrap();
        writer.draw(&render_panel(&completed_state(), 0)).unwrap();
    }
    let output = String::from_utf8(buffer).unwrap();
    assert!(output.starts_with("prompt line\n"));
    assert!(output.contains(&format!("\x1b[{}A", panel_height(0, false))));
    assert!(output.ends_with("\r\n"));
}

#[test]
fn identical_panel_is_not_drawn_twice() {
    let mut buffer = Vec::new();
    {
        let mut writer = PanelWriter::new(&mut buffer);
        let lines = render_panel(&ProgressState::default(), 0);
        writer.draw(&lines).unwrap();
        writer.draw(&lines).unwrap();
    }
    let output = String::from_utf8(buffer).unwrap();
    assert_eq!(output.matches("TAKUMI VID DL").count(), 1);
}

#[tokio::test]
async fn run_panel_exits_when_channel_closes() {
    for (state, marker) in [(completed_state(), "READY"), (failed_state(), "FAILED")] {
        let (tx, rx) = watch::channel(state);
        drop(tx);
        let mut rx = rx;
        let mut buffer = Vec::new();
        run_panel(
            &mut rx,
            PanelWriter::new(&mut buffer),
            Duration::from_millis(1),
        )
        .await
        .unwrap();
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains(marker), "final panel must show {marker}");
        assert_eq!(output.matches("TAKUMI VID DL").count(), 1);
    }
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
    assert!(
        output.contains("Runtime download") || output.contains("runtime dl"),
        "{output}"
    );
    assert!(output.contains("network down"), "{output}");
    assert!(output.is_ascii());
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
    assert!(output.contains("download      :"), "{output}");
    assert!(output.trim_end().ends_with("="), "{output}");
    assert!(output.is_ascii());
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
    eprintln!("ACTUAL_ERR=[{}]", err);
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
    eprintln!("ACTUAL_OUT=[{}]", out);
    assert!(out.contains("ダウンロード: 動画.webm"));
}

#[test]
fn panel_width_is_144() {
    let lines = render_panel(&ProgressState::default(), 0);
    assert!(lines
        .iter()
        .all(|line| crate::ui::strip_ansi(line).chars().count() == 144));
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
    let joined: String = download
        .logs
        .iter()
        .filter(|line| !line.is_empty())
        .cloned()
        .collect();
    assert_eq!(joined, long);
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

#[test]
fn render_panel_includes_download_sections() {
    let state = download_state();
    let lines = render_panel(&state, 0);
    let text = crate::ui::strip_ansi(&lines.join("\n"));
    assert!(text.contains("yt-dlp Command"));
    assert!(text.contains("yt-dlp Output"));
    assert!(text.contains("Download Status"));
    assert!(text.contains("Bootstrap"));
    assert!(text.contains("Runtime"));
    assert!(text.contains("Status"));
    assert!(text.contains("● 正常"), "{text}");
    assert!(text.contains("line2"));
    assert!(text.contains("line11"));
    assert!(!text.contains("line0"));
}

#[test]
fn render_panel_keeps_ten_log_rows() {
    let state = download_state();
    let lines = render_panel(&state, 0);
    let text = crate::ui::strip_ansi(&lines.join("\n"));
    let all: Vec<&str> = text.lines().collect();
    let download = all
        .iter()
        .position(|line| line.contains("yt-dlp Output"))
        .unwrap();
    let result = all
        .iter()
        .skip(download + 1)
        .position(|line| line.contains("Download Status"))
        .unwrap()
        + download
        + 1;
    assert_eq!(result - download - 1, 10);
}

#[test]
fn render_panel_grows_with_log_lines_until_ten() {
    let mut state = completed_state();
    state.apply(ProgressEvent::DownloadStarted {
        command_lines: Vec::new(),
    });
    for index in 0..3 {
        state.apply(ProgressEvent::DownloadLine {
            text: format!("l{index}"),
            stderr: false,
        });
    }
    let height3 = panel_height_with_download(6, true, state.download.as_ref());
    for index in 3..12 {
        state.apply(ProgressEvent::DownloadLine {
            text: format!("l{index}"),
            stderr: false,
        });
    }
    let height10 = panel_height_with_download(6, true, state.download.as_ref());
    assert_eq!(height10 - height3, 7);
    assert_eq!(state.download.as_ref().unwrap().logs.len(), 10);
}

#[test]
fn render_panel_shows_download_issues_with_colors() {
    let state = download_state();
    let joined = render_panel(&state, 0).join("\n");
    assert!(joined.contains("Download Status"));
    assert!(joined.contains("! ERROR: test error"));
    assert!(joined.contains("! WARNING: test warning"));
    assert!(joined.contains("\x1b[91m"));
    assert!(joined.contains("\x1b[93m"));
}

#[test]
fn download_result_has_status_marker() {
    let state = download_state();
    let joined = render_panel(&state, 0).join("\n");
    assert!(joined.contains("● 正常"));

    let mut error_state = state;
    if let Some(download) = &mut error_state.download {
        download.result = Some("エラー（exit code 2）".into());
    }
    let joined = render_panel(&error_state, 0).join("\n");
    assert!(joined.contains("✗ エラー（exit code 2）"));
}

#[test]
fn panel_height_with_download_counts_sections() {
    let state = download_state();
    assert_eq!(
        panel_height_with_download(6, true, None),
        panel_height(6, true)
    );
    let display = state.download.as_ref().unwrap();
    assert_eq!(
        panel_height_with_download(6, true, Some(display)),
        (panel_height(6, true) as usize
            + 1
            + display.command_lines.len()
            + 1
            + display.logs.len()
            + 1
            + display.issues.len()
            + 1) as u16
    );
}

#[test]
fn panel_writer_download_redraw_keeps_height() {
    let state = download_state();
    let mut updated = state.clone();
    updated.apply(ProgressEvent::DownloadLine {
        text: "extra line".into(),
        stderr: false,
    });
    let first = render_panel(&state, 0);
    let second = render_panel(&updated, 0);
    assert_eq!(first.len(), second.len());

    let mut buffer = Vec::new();
    {
        let mut writer = PanelWriter::new(&mut buffer);
        writer.draw(&first).unwrap();
        writer.draw(&second).unwrap();
    }
    let output = String::from_utf8(buffer).unwrap();
    assert!(output.contains(&format!("\x1b[{}A", first.len())));
}
