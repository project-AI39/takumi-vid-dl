mod options_tests {
    use crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::Terminal;

    use crate::ui::tui::options::{
        handle_event, options_areas, parse_help, render_options, Focus, OptionsState, LIST_ROWS,
    };
    use crate::ui::tui::{footer_area, footer_buttons, Nav};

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
            .map(|index| crate::ui::tui::options::OptionEntry {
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
    fn inserting_option_selects_the_placeholder_and_typing_replaces_it() {
        let mut state = state();
        state.selected = 2;
        state.insert_selected();
        assert!(state.input.contains("--format <FORMAT>"));
        assert!(state.selection.is_some());
        state.insert_char('b');
        assert!(state.input.contains("--format b"));
        assert!(state.selection.is_none());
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
    fn tab_and_click_change_focus() {
        let mut state = state();
        let canvas = Rect::new(0, 0, 108, 34);
        let area = Rect::new(2, 2, 104, 28);
        let buttons = footer_buttons(footer_area(canvas));
        assert_eq!(state.focus, Focus::List);
        assert_eq!(
            handle_event(
                &mut state,
                key(KeyCode::Tab, KeyModifiers::NONE),
                area,
                &buttons
            ),
            Nav::Stay
        );
        assert_eq!(state.focus, Focus::Description);

        let areas = options_areas(area);
        let click = Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: areas.list.x + 1,
            row: areas.list.y + 1,
            modifiers: KeyModifiers::NONE,
        });
        handle_event(&mut state, click, area, &buttons);
        assert_eq!(state.focus, Focus::List);
    }

    #[test]
    fn q_quits_only_in_list_and_ctrl_c_always_quits() {
        let mut state = state();
        let canvas = Rect::new(0, 0, 108, 34);
        let area = Rect::new(2, 2, 104, 28);
        let buttons = footer_buttons(footer_area(canvas));
        state.focus = Focus::Command;
        assert_eq!(
            handle_event(
                &mut state,
                key(KeyCode::Char('q'), KeyModifiers::NONE),
                area,
                &buttons
            ),
            Nav::Stay
        );
        assert!(state.input.contains('q'));
        state.focus = Focus::List;
        assert_eq!(
            handle_event(
                &mut state,
                key(KeyCode::Char('q'), KeyModifiers::NONE),
                area,
                &buttons
            ),
            Nav::Quit
        );
        state.focus = Focus::Command;
        assert_eq!(
            handle_event(
                &mut state,
                key(KeyCode::Char('c'), KeyModifiers::CONTROL),
                area,
                &buttons
            ),
            Nav::Quit
        );
    }

    #[test]
    fn list_keys_move_insert_and_go_back() {
        let mut state = state();
        let canvas = Rect::new(0, 0, 108, 34);
        let area = Rect::new(2, 2, 104, 28);
        let buttons = footer_buttons(footer_area(canvas));
        handle_event(
            &mut state,
            key(KeyCode::Down, KeyModifiers::NONE),
            area,
            &buttons,
        );
        assert_eq!(state.selected, 1);
        handle_event(
            &mut state,
            key(KeyCode::Char('j'), KeyModifiers::NONE),
            area,
            &buttons,
        );
        assert_eq!(state.selected, 2);
        handle_event(
            &mut state,
            key(KeyCode::Enter, KeyModifiers::NONE),
            area,
            &buttons,
        );
        assert!(state.input.contains("--format"));
        assert_eq!(
            handle_event(
                &mut state,
                key(KeyCode::Esc, KeyModifiers::NONE),
                area,
                &buttons
            ),
            Nav::Back
        );
    }

    #[test]
    fn areas_are_centered_and_scrollbars_span_bodies() {
        let area = Rect::new(0, 0, 108, 34);
        let areas = options_areas(area);
        assert_eq!(areas.list.width, (area.width - 1) / 2);
        assert_eq!(areas.description.x, areas.list.x + areas.list.width + 1);
        assert!(areas.command.height >= 3);

        let state = state();
        let backend = TestBackend::new(108, 34);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| render_options(frame, area, &state, area))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let mut track_height = 0;
        for y in areas.list.y + 1..areas.list.y + areas.list.height - 1 {
            if buffer[(areas.list.right() - 1, y)].symbol() != " " {
                track_height += 1;
            }
        }
        assert!(
            track_height >= areas.list.height - 2,
            "scrollbar does not span the body"
        );
    }

    #[test]
    fn render_shows_list_scrollbar_description_command_and_input() {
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
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();

        assert!(text.contains("OPTIONS"));
        assert!(text.contains("--format"));
        assert!(text.contains("yt-dlp"));
        assert!(text.contains('│') || text.contains('█'));
    }
}
