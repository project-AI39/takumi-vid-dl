use super::*;
use crate::core::progress::{ResultData, ResultKey};
use crate::core::result::ResultRow;
use crate::ui::render::{panel_height, SPINNER, VERSION};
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
        "Progress",
        "Result",
        "Summary",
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
    assert!(text.contains("portable runtime bootstrap"));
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

#[test]
fn strip_ansi_removes_escapes_and_cr() {
    assert_eq!(
        crate::ui::strip_ansi("\x1b[31mred\x1b[0m\r\nnext"),
        "red\nnext"
    );
    assert_eq!(crate::ui::strip_ansi("a\x1b]0;title\x07b"), "ab");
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
fn result_label_distinguishes_three_states() {
    assert_eq!(result_label(0, Some(0)), "正常");
    assert_eq!(result_label(2, Some(0)), "問題あり（stderr 2行）");
    assert_eq!(result_label(1, Some(2)), "エラー（exit code 2）");
}

#[test]
fn download_lines_appends_in_order_and_counts_stderr() {
    let mut sink = DownloadLines::new(Vec::new(), Vec::new());
    sink.section("Command", false).unwrap();
    sink.text("exe --encoding utf-8").unwrap();
    sink.section("Download", false).unwrap();
    sink.line("first", false);
    sink.line("\x1b[33mWARNING: x\x1b[0m", true);
    sink.result("問題あり（stderr 1行）", false).unwrap();

    let out = String::from_utf8(sink.out.borrow().clone()).unwrap();
    let err = String::from_utf8(sink.err.borrow().clone()).unwrap();
    assert!(out.find("+==== Command ====+").unwrap() < out.find("exe --encoding utf-8").unwrap());
    assert!(out.find("exe --encoding utf-8").unwrap() < out.find("+==== Download ====+").unwrap());
    assert!(out.contains("first"));
    assert_eq!(err, "WARNING: x\n");
    assert_eq!(sink.stderr_lines(), 1);
    assert!(out.contains("問題あり（stderr 1行）"));
    assert!(!out.contains('\x1b'));
}

#[test]
fn download_lines_styled_sections_use_ansi_only_for_headers() {
    let mut sink = DownloadLines::new(Vec::new(), Vec::new());
    sink.section("Command", true).unwrap();
    sink.line("plain line", false);
    let out = String::from_utf8(sink.out.borrow().clone()).unwrap();
    assert!(out.contains("\x1b[97m"));
    assert!(out.contains("plain line"));
}
