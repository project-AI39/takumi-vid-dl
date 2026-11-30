mod options_tests {
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::Terminal;

    use crate::ui::tui::options::{
        parse_help, render_options, Focus, OptionEntry, OptionsState, LIST_ROWS,
    };
    use crate::ui::tui::Nav;

    const SAMPLE: &str = "  General Options:\n\
        \x20   -h, --help                      Print this help text and exit\n\
        \x20   --version                       Print program version and exit\n\
        \x20 Video Format Options:\n\
        \x20   -f, --format FORMAT             Video format code\n\
        \x20                                   See FORMAT SELECTION for details\n\
        \x20   -x, --extract-audio             Convert video files to audio-only\n";

    fn state() -> OptionsState {
        OptionsState {
            entries: parse_help(SAMPLE),
            help_loaded: true,
            ..Default::default()
        }
    }

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(code, modifiers))
    }

    #[test]
    fn parse_help_extracts_sections_options_and_continuations() {
        let entries = parse_help(SAMPLE);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].short.as_deref(), Some("-h"));
        assert_eq!(entries[0].long, "help");
        assert_eq!(entries[0].section, "General Options");
        assert_eq!(entries[2].long, "format");
        assert_eq!(entries[2].metavar.as_deref(), Some("FORMAT"));
        assert!(entries[2].description[0].contains("Video format code"));
        assert!(entries[2].description[1].contains("FORMAT SELECTION"));
        assert_eq!(entries[3].short.as_deref(), Some("-x"));
        assert_eq!(entries[3].metavar, None);
    }

    #[test]
    fn selection_moves_and_scrolls_within_bounds() {
        let mut state = state();
        state.entries = (0..30)
            .map(|index| OptionEntry {
                section: "Test".to_string(),
                short: None,
                long: format!("option-{index}"),
                metavar: None,
                description: vec![format!("description {index}")],
            })
            .collect();
        for _ in 0..(LIST_ROWS + 2) {
            state.move_selection(1);
        }
        assert_eq!(state.selected, LIST_ROWS + 2);
        assert!(state.scroll > 0);
        for _ in 0..100 {
            state.move_selection(-1);
        }
        assert_eq!(state.selected, 0);
        assert_eq!(state.scroll, 0);
    }

    #[test]
    fn space_inserts_selected_option_at_the_end_of_command() {
        let mut state = state();
        state.selected = 2;
        assert_eq!(
            crate::ui::tui::options::handle_event(
                &mut state,
                key(KeyCode::Char(' '), KeyModifiers::NONE)
            ),
            Nav::Stay
        );
        assert!(state.input.contains("--format <FORMAT>"));
        assert!(state.selection.is_some());
    }

    #[test]
    fn flag_without_metavar_is_inserted_alone() {
        let mut state = state();
        state.selected = 3;
        state.insert_selected();
        assert!(state.input.contains("--extract-audio"));
        assert!(state.selection.is_none());
    }

    #[test]
    fn typing_replaces_the_placeholder() {
        let mut state = state();
        state.selected = 2;
        state.insert_selected();
        state.insert_char('b');
        assert!(state.input.contains("--format b"));
        assert!(state.selection.is_none());
    }

    #[test]
    fn input_editing_supports_backspace_and_cursor() {
        let mut state = state();
        state.focus = Focus::Command;
        state.insert_char('a');
        state.insert_char('b');
        state.backspace();
        assert_eq!(state.input, "a");
        state.move_left();
        state.insert_char('z');
        assert_eq!(state.input, "za");
    }

    #[test]
    fn tab_cycles_only_three_areas() {
        let mut state = state();
        assert_eq!(state.focus, Focus::List);
        for expected in [Focus::Description, Focus::Command, Focus::List] {
            assert_eq!(
                crate::ui::tui::options::handle_event(
                    &mut state,
                    key(KeyCode::Tab, KeyModifiers::NONE)
                ),
                Nav::Stay
            );
            assert_eq!(state.focus, expected);
        }
    }

    #[test]
    fn enter_advances_and_esc_goes_back() {
        let mut state = state();
        assert_eq!(
            crate::ui::tui::options::handle_event(
                &mut state,
                key(KeyCode::Enter, KeyModifiers::NONE)
            ),
            Nav::Next
        );
        assert_eq!(
            crate::ui::tui::options::handle_event(
                &mut state,
                key(KeyCode::Esc, KeyModifiers::NONE)
            ),
            Nav::Back
        );
    }

    #[test]
    fn ctrl_c_quits_without_mouse() {
        let mut state = state();
        assert_eq!(
            crate::ui::tui::options::handle_event(
                &mut state,
                key(KeyCode::Char('c'), KeyModifiers::CONTROL)
            ),
            Nav::Quit
        );
    }

    #[test]
    fn list_keys_move_selection_and_description_scrolls() {
        let mut state = state();
        crate::ui::tui::options::handle_event(&mut state, key(KeyCode::Down, KeyModifiers::NONE));
        assert_eq!(state.selected, 1);
        state.focus = Focus::Description;
        state.description_scroll = 3;
        state.scroll_description(1, 8);
        assert_eq!(state.description_scroll, 0);
    }

    #[test]
    fn key_hint_changes_with_focus() {
        assert!(Focus::List.key_hint().contains("space"));
        assert!(Focus::Description.key_hint().contains("↑"));
        assert!(Focus::Command.key_hint().contains("←"));
    }

    #[test]
    fn cursor_blinks_without_changing_text() {
        let state = state();
        let backend = TestBackend::new(108, 34);
        let mut terminal = Terminal::new(backend).unwrap();
        let area = Rect::new(0, 0, 108, 34);
        let render = |tick: usize| {
            let mut terminal = Terminal::new(TestBackend::new(108, 34)).unwrap();
            terminal
                .draw(|frame| render_options(frame, area, &state, area, tick))
                .unwrap();
            terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|c| c.symbol())
                .collect::<String>()
        };
        let _ = &mut terminal;
        let even = render(0);
        let odd = render(1);
        assert!(even.contains("yt-dlp"));
        assert_eq!(even, odd);
    }

    #[test]
    fn key_help_line_is_rendered_at_the_bottom() {
        let state = state();
        let backend = TestBackend::new(108, 34);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_options(
                    frame,
                    Rect::new(0, 0, 108, 34),
                    &state,
                    Rect::new(0, 0, 108, 34),
                    0,
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("Tab"), "key help line missing");
        assert!(text.contains("esc"), "key help line missing");
        assert!(text.contains("enter"), "key help line missing");
    }

    #[test]
    fn render_shows_list_description_and_command() {
        let mut state = state();
        state.insert_char('x');
        let backend = TestBackend::new(108, 34);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_options(
                    frame,
                    Rect::new(0, 0, 108, 34),
                    &state,
                    Rect::new(0, 0, 108, 34),
                    0,
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("OPTIONS"));
        assert!(text.contains("--format"));
        assert!(text.contains("yt-dlp"));
        assert!(text.contains('│') || text.contains('█'));
        assert!(text.contains("Tab"));
    }
}
