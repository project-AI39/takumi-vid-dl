mod tui_tests {
    use std::cell::Cell;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    use anyhow::{anyhow, Result};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseEvent};
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    use ratatui::Terminal;
    use tokio::sync::watch;

    use crate::core::progress::{DownloadDisplay, ProgressState, ResultData, Stage, StageStatus};
    use crate::ui::tui::options::OptionsState;
    use crate::ui::tui::{
        advance_after_bootstrap, canvas_rect, event_to_nav, footer_area, footer_buttons, navigate,
        render_frame, to_canvas_event, Guard, Nav, Screen, TerminalMode,
    };

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(code, modifiers))
    }

    fn click(column: u16, row: u16) -> Event {
        Event::Mouse(MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        })
    }

    #[test]
    fn navigate_follows_declared_order() {
        let mut screen = Screen::Logo;
        for expected in Screen::ALL.iter().skip(1) {
            screen = navigate(screen, Nav::Next).unwrap();
            assert_eq!(screen, *expected);
        }
    }

    #[test]
    fn navigate_goes_back_in_declared_order() {
        let mut screen = Screen::Run;
        for expected in Screen::ALL.iter().rev().skip(1) {
            screen = navigate(screen, Nav::Back).unwrap();
            assert_eq!(screen, *expected);
        }
    }

    #[test]
    fn navigate_stays_at_boundaries() {
        assert_eq!(navigate(Screen::Logo, Nav::Back), Some(Screen::Logo));
        assert_eq!(navigate(Screen::Run, Nav::Next), Some(Screen::Run));
        assert_eq!(navigate(Screen::Options, Nav::Stay), Some(Screen::Options));
    }

    #[test]
    fn navigate_quits_from_any_screen() {
        for screen in Screen::ALL {
            assert_eq!(navigate(screen, Nav::Quit), None);
        }
    }

    #[test]
    fn key_events_map_to_navigation() {
        let buttons = footer_buttons(ratatui::layout::Rect::new(0, 21, 100, 3));
        assert_eq!(
            event_to_nav(key(KeyCode::Enter, KeyModifiers::NONE), &buttons),
            Nav::Next
        );
        assert_eq!(
            event_to_nav(key(KeyCode::Esc, KeyModifiers::NONE), &buttons),
            Nav::Back
        );
        assert_eq!(
            event_to_nav(key(KeyCode::Char('q'), KeyModifiers::NONE), &buttons),
            Nav::Quit
        );
        assert_eq!(
            event_to_nav(key(KeyCode::Char('c'), KeyModifiers::CONTROL), &buttons),
            Nav::Quit
        );
        assert_eq!(
            event_to_nav(key(KeyCode::Char('a'), KeyModifiers::NONE), &buttons),
            Nav::Stay
        );
    }

    #[test]
    fn mouse_clicks_match_keyboard_navigation() {
        let buttons = footer_buttons(ratatui::layout::Rect::new(0, 21, 100, 3));
        for button in &buttons {
            let point = (button.area.x + 1, button.area.y);
            assert_eq!(event_to_nav(click(point.0, point.1), &buttons), button.nav);
        }
        assert_eq!(event_to_nav(click(0, 0), &buttons), Nav::Stay);
    }

    #[test]
    fn bootstrap_completion_waits_for_animation() {
        let mut state = ProgressState::default();
        state.finished = true;
        assert_eq!(
            advance_after_bootstrap(Screen::Logo, &state, 0.5),
            Screen::Logo
        );
        assert_eq!(
            advance_after_bootstrap(Screen::Logo, &state, 1.0),
            Screen::Result
        );
        assert_eq!(
            advance_after_bootstrap(Screen::Options, &state, 1.0),
            Screen::Options
        );
    }

    fn render(screen: Screen, state: &ProgressState, tick: usize) -> String {
        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| render_frame(frame, screen, state, tick, 0.5, &OptionsState::default()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let width = buffer.area.width as usize;
        let mut text = String::new();
        for row in buffer.content().chunks(width) {
            for cell in row {
                text.push_str(cell.symbol());
            }
            text.push('\n');
        }
        text
    }

    #[test]
    fn all_screens_render_title_footer_and_placeholder() {
        let state = ProgressState::default();
        for screen in Screen::ALL {
            let text = render(screen, &state, 0);
            let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
            if screen == Screen::Logo {
                assert!(
                    text.chars().any(|ch| ch != ' ' && !ch.is_whitespace()),
                    "missing braille art on logo"
                );
                assert!(!compact.contains("LOGO"));
                assert!(!compact.contains("[Enter次へ]"));
                assert!(!compact.contains("[Esc戻る]"));
                assert!(!compact.contains("[q終了]"));
                continue;
            }
            if screen == Screen::Result {
                assert!(
                    text.lines()
                        .take(5)
                        .any(|line| line.chars().any(|ch| ch != ' ' && !ch.is_whitespace())),
                    "missing result headline"
                );
                assert!(!compact.contains("（仮画面）"));
            } else {
                assert!(
                    text.contains(screen.title()),
                    "missing title for {screen:?}"
                );
            }
            assert!(
                compact.contains("[Enter次へ]"),
                "missing next button for {screen:?}: {text}"
            );
            assert!(
                compact.contains("[Esc戻る]"),
                "missing back button for {screen:?}"
            );
            assert!(
                compact.contains("[q終了]"),
                "missing quit button for {screen:?}"
            );
            if screen != Screen::Result && screen != Screen::Options {
                assert!(
                    compact.contains("（仮画面）"),
                    "missing placeholder for {screen:?}"
                );
            }
        }
    }

    #[test]
    fn full_screen_has_no_panel_border_and_footer_stays_at_bottom() {
        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let state = ProgressState::default();
        terminal
            .draw(|frame| {
                render_frame(
                    frame,
                    Screen::Logo,
                    &state,
                    0,
                    0.5,
                    &OptionsState::default(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let background = Color::Rgb(12, 14, 24);
        for (x, y) in [(0, 0), (99, 0), (0, 23), (99, 23)] {
            assert_eq!(
                buffer[(x, y)].bg,
                background,
                "background missing at ({x}, {y})"
            );
        }
        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(!text.contains('╔'), "panel border still rendered");
        assert!(!text.contains('═'), "panel border still rendered");
        let logo_has_button =
            (22u16..40).any(|column| buffer[(column, 22)].bg == Color::LightMagenta);
        assert!(!logo_has_button, "logo screen must not have footer buttons");

        terminal
            .draw(|frame| {
                render_frame(
                    frame,
                    Screen::Options,
                    &state,
                    0,
                    0.5,
                    &OptionsState::default(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let has_button = (22u16..40).any(|column| buffer[(column, 22)].bg == Color::LightMagenta);
        assert!(has_button, "footer button missing on options screen");
    }

    #[test]
    fn logo_keeps_two_cell_margin_on_all_sides() {
        let backend = TestBackend::new(100, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let state = ProgressState::default();
        terminal
            .draw(|frame| {
                render_frame(
                    frame,
                    Screen::Logo,
                    &state,
                    0,
                    1.0,
                    &OptionsState::default(),
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        for x in 0u16..100 {
            assert_eq!(buffer[(x, 0)].symbol(), " ");
            assert_eq!(buffer[(x, 1)].symbol(), " ");
            assert_eq!(buffer[(x, 23)].symbol(), " ");
            assert_eq!(buffer[(x, 22)].symbol(), " ");
        }
        for y in 0u16..24 {
            assert_eq!(buffer[(0, y)].symbol(), " ");
            assert_eq!(buffer[(1, y)].symbol(), " ");
            assert_eq!(buffer[(99, y)].symbol(), " ");
            assert_eq!(buffer[(98, y)].symbol(), " ");
        }
        let has_drawing = (2u16..98).any(|x| buffer[(x, 21)].symbol() != " ");
        assert!(has_drawing, "logo must draw right up to the inner margin");
    }

    #[test]
    fn background_is_visible_outside_the_centered_canvas() {
        let backend = TestBackend::new(140, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        let state = ProgressState::default();
        let expected = canvas_rect(ratatui::layout::Rect::new(0, 0, 140, 40));
        assert_eq!(expected.x, 16);
        assert_eq!(expected.y, 3);
        for screen in Screen::ALL {
            terminal
                .draw(|frame| render_frame(frame, screen, &state, 0, 0.5, &OptionsState::default()))
                .unwrap();
            let buffer = terminal.backend().buffer();
            assert_eq!(
                buffer[(0, 0)].symbol(),
                "▀",
                "background missing for {screen:?}"
            );
            assert_eq!(
                buffer[(139, 39)].symbol(),
                "▀",
                "background missing for {screen:?}"
            );
            assert_eq!(buffer[(expected.x, expected.y)].bg, Color::Rgb(12, 14, 24));
        }
    }

    #[test]
    fn mouse_click_is_mapped_to_canvas_coordinates() {
        let canvas = canvas_rect(ratatui::layout::Rect::new(0, 0, 140, 40));
        let buttons = footer_buttons(footer_area(canvas));
        let absolute = click(
            buttons[0].area.x + canvas.x + 1,
            buttons[0].area.y + canvas.y,
        );
        let nav = event_to_nav(to_canvas_event(absolute, canvas), &buttons);
        assert_eq!(nav, Nav::Next);
    }

    #[test]
    fn placeholder_screens_hide_runtime_values() {
        let mut state = ProgressState::default();
        state.result = Some(ResultData::default());
        state.download = Some(DownloadDisplay {
            command_lines: vec!["SECRET_COMMAND".to_string()],
            ..Default::default()
        });
        state.set(Stage::VersionCheck, StageStatus::Success);
        for screen in Screen::ALL.iter().skip(1) {
            let text = render(*screen, &state, 0);
            assert!(
                !text.contains("SECRET_COMMAND"),
                "leaked data on {screen:?}"
            );
        }
    }

    #[test]
    fn logo_shows_only_block_art_without_progress_text() {
        let mut state = ProgressState::default();
        state.set(Stage::OsDetection, StageStatus::Success);
        state.set(Stage::RuntimeDownload, StageStatus::Running);
        let text = render(Screen::Logo, &state, 0);
        assert!(text.chars().any(|ch| ch != ' ' && !ch.is_whitespace()));
        assert!(!text.contains('▰'));
        assert!(!text.contains('▱'));
        assert!(!text.contains("1/8"));
        assert!(!text.contains("Runtime download"));
        assert!(!text.contains('%'));
        assert!(!text.contains("bytes"));
    }

    #[test]
    fn result_screen_shows_bootstrap_error() {
        let mut state = ProgressState::default();
        state.error = Some("bootstrap failed".to_string());
        state.finished = true;
        let text = render(Screen::Result, &state, 0);
        assert!(text.contains("bootstrap failed"));
    }

    thread_local! {
        static ENTERS: Cell<usize> = const { Cell::new(0) };
        static EXITS: Cell<usize> = const { Cell::new(0) };
    }

    struct FakeMode;

    impl TerminalMode for FakeMode {
        fn enter() -> Result<()> {
            ENTERS.with(|count| count.set(count.get() + 1));
            Ok(())
        }

        fn exit() {
            EXITS.with(|count| count.set(count.get() + 1));
        }
    }

    #[test]
    fn guard_restores_mode_on_normal_exit() {
        {
            let _guard = Guard::<FakeMode>::new().unwrap();
        }
        assert_eq!(ENTERS.with(Cell::get), 1);
        assert_eq!(EXITS.with(Cell::get), 1);
    }

    #[test]
    fn guard_restores_mode_on_error_exit() {
        fn failing() -> Result<()> {
            let _guard = Guard::<FakeMode>::new()?;
            Err(anyhow!("failed"))
        }
        assert!(failing().is_err());
        assert_eq!(EXITS.with(Cell::get), 1);
    }

    #[test]
    fn guard_restores_mode_on_panic() {
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _guard = Guard::<FakeMode>::new().unwrap();
            panic!("interrupted");
        }));
        assert!(result.is_err());
        assert_eq!(EXITS.with(Cell::get), 1);
    }

    #[test]
    fn watch_channel_starts_with_logo_state() {
        let (_tx, rx) = watch::channel(ProgressState::default());
        assert_eq!(
            advance_after_bootstrap(Screen::Logo, &rx.borrow(), 0.0),
            Screen::Logo
        );
    }
}
