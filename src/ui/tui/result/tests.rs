mod result_tests {
    use std::time::Duration;

    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    use ratatui::Terminal;

    use crate::core::progress::{ProgressState, Stage, StageStatus};
    use crate::core::result::{ResultData, ResultKey, ResultRow};
    use crate::ui::tui::options::OptionsState;
    use crate::ui::tui::{render_frame, Screen};

    fn rows() -> Vec<ResultRow> {
        [
            (ResultKey::Platform, "windows-x64"),
            (
                ResultKey::RuntimeDirectory,
                "D:\\apps\\.takumi-vid-dl\\runtime",
            ),
            (ResultKey::Node, "v22.11.0"),
            (
                ResultKey::Ffmpeg,
                "ffmpeg version 7.1 Copyright (c) 2000-2025",
            ),
            (
                ResultKey::Ffprobe,
                "ffprobe version 7.1 Copyright (c) 2000-2025",
            ),
            (ResultKey::Ytdlp, "2026.11.24.232653"),
        ]
        .into_iter()
        .map(|(key, value)| ResultRow {
            key,
            value: value.to_string(),
        })
        .collect()
    }

    fn success_state() -> ProgressState {
        let mut state = ProgressState::default();
        for stage in Stage::ALL {
            state.set(stage, StageStatus::Success);
        }
        state.result = Some(ResultData {
            rows: rows(),
            elapsed: Duration::from_millis(3200),
        });
        state.finished = true;
        state
    }

    fn render(width: u16, height: u16, state: &ProgressState) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_frame(
                    frame,
                    Screen::Result,
                    state,
                    0,
                    1.0,
                    &OptionsState::default(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let stride = buffer.area.width as usize;
        let mut text = String::new();
        for row in buffer.content().chunks(stride) {
            for cell in row {
                text.push_str(cell.symbol());
            }
            text.push('\n');
        }
        text
    }

    fn has_headline(text: &str) -> bool {
        text.lines()
            .take(5)
            .any(|line| line.chars().any(|ch| ch != ' ' && !ch.is_whitespace()))
    }

    fn headline_has_color(width: u16, height: u16, state: &ProgressState, expected: Color) -> bool {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_frame(
                    frame,
                    Screen::Result,
                    state,
                    0,
                    1.0,
                    &OptionsState::default(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..5u16).any(|y| (0..width).any(|x| buffer[(x, y)].fg == expected))
    }

    #[test]
    fn success_screen_shows_headline_stages_runtime_and_summary() {
        let state = success_state();
        let text = render(100, 28, &state);
        assert!(has_headline(&text));
        assert!(text.contains("BOOTSTRAP"));
        assert!(text.contains("RUNTIME"));
        assert!(text.contains("8/8 stages"));
        assert!(text.contains("3.2s"));
        assert!(text.contains("elapsed"));
        for stage in Stage::ALL {
            assert!(
                text.contains(stage.label()),
                "missing stage {}",
                stage.label()
            );
        }
        for value in [
            "windows-x64",
            "v22.11.0",
            "2026.11.24.232653",
            "done",
            "skip",
        ] {
            assert!(text.contains(value), "missing {value}");
        }
        assert!(headline_has_color(100, 28, &state, Color::LightGreen));
    }

    #[test]
    fn all_six_runtime_labels_are_shown() {
        let state = success_state();
        let text = render(100, 28, &state);
        for label in [
            "Platform", "Runtime", "Node.js", "FFmpeg", "ffprobe", "yt-dlp",
        ] {
            assert!(text.contains(label), "missing label {label}");
        }
    }

    #[test]
    fn copyright_is_trimmed_from_ffmpeg_values() {
        let state = success_state();
        let text = render(100, 28, &state);
        assert!(!text.contains("Copyright"));
        assert!(text.contains("ffmpeg version 7.1"));
        assert!(text.contains("ffprobe version 7.1"));
    }

    #[test]
    fn failure_screen_shows_reason_and_failed_markers() {
        let mut state = success_state();
        state.error = Some("download failed".to_string());
        state.set(
            Stage::RuntimeDownload,
            StageStatus::Failed("checksum mismatch".to_string()),
        );
        state.set(Stage::RuntimeChecksum, StageStatus::Aborted);
        let text = render(100, 28, &state);
        assert!(has_headline(&text));
        assert!(text.contains("download failed"));
        assert!(text.contains("checksum mismatch"));
        assert!(text.contains("✗"));
        assert!(text.contains("–"));
        assert!(text.contains("error"));
        assert!(text.contains("halt"));
        assert!(headline_has_color(100, 28, &state, Color::LightRed));
    }

    #[test]
    fn partial_runtime_rows_are_shown_on_failure() {
        let mut state = ProgressState::default();
        state.finished = true;
        state.error = Some("failed early".to_string());
        state.result = Some(ResultData {
            rows: rows()[..2].to_vec(),
            elapsed: Duration::from_millis(100),
        });
        let text = render(100, 28, &state);
        assert!(text.contains("windows-x64"));
        assert!(!text.contains("v22.11.0"));
    }

    #[test]
    fn download_details_are_never_rendered() {
        let mut state = success_state();
        state.download = Some(crate::core::progress::DownloadDisplay {
            command_lines: vec!["SECRET_COMMAND".to_string()],
            ..Default::default()
        });
        let text = render(100, 28, &state);
        assert!(!text.contains("SECRET_COMMAND"));
    }

    #[test]
    fn footer_buttons_are_rendered_at_the_bottom() {
        let state = success_state();
        let backend = TestBackend::new(100, 28);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_frame(
                    frame,
                    Screen::Result,
                    &state,
                    0,
                    1.0,
                    &OptionsState::default(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let has_button = buffer[(2, 26)].bg == Color::Rgb(30, 34, 52)
            || buffer[(92, 26)].bg == Color::Rgb(30, 34, 52);
        assert!(has_button, "footer buttons missing");
    }

    #[test]
    fn narrow_terminal_stacks_sections_without_losing_data() {
        let state = success_state();
        let text = render(60, 40, &state);
        assert!(has_headline(&text));
        assert!(text.contains("BOOTSTRAP"));
        assert!(text.contains("RUNTIME"));
        assert!(text.contains("yt-dlp"));
        assert!(text.contains("8/8 stages"));
    }
}
