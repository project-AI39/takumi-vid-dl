mod logo_tests {
    use ratatui::backend::TestBackend;
    use ratatui::layout::Rect;
    use ratatui::style::Color;
    use ratatui::Terminal;

    use crate::ui::tui::logo::{logo_color, render_logo};

    fn render(width: u16, height: u16, flow: f32, tick: usize) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_logo(frame, Rect::new(0, 0, width, height), flow, tick);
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

    fn brightness(color: Color) -> u32 {
        match color {
            Color::Rgb(red, green, blue) => red as u32 + green as u32 + blue as u32,
            _ => 0,
        }
    }

    #[test]
    fn flow_zero_is_all_white() {
        for column in [0u16, 10, 60, 99] {
            assert_eq!(logo_color(column, 0.0, 0, 100), Color::White);
        }
    }

    #[test]
    fn reached_tiles_are_colored_and_unreached_stay_white() {
        assert_ne!(logo_color(20, 0.5, 0, 100), Color::White);
        assert_eq!(logo_color(80, 0.5, 0, 100), Color::White);
    }

    #[test]
    fn pulse_changes_without_flow_change() {
        assert_ne!(logo_color(20, 0.5, 0, 100), logo_color(20, 0.5, 3, 100));
    }

    #[test]
    fn glow_is_brightest_at_the_leading_edge() {
        assert!(brightness(logo_color(49, 0.5, 0, 100)) > brightness(logo_color(20, 0.5, 0, 100)));
    }

    #[test]
    fn same_screen_column_has_same_color_in_both_right_arts() {
        let backend = TestBackend::new(100, 20);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| render_logo(frame, Rect::new(0, 0, 100, 20), 0.5, 1))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let mut checked = 0;
        for column in 43u16..80 {
            for top in 0u16..9 {
                let bottom = top + 10;
                if buffer[(column, top)].fg != Color::Reset
                    && buffer[(column, bottom)].fg != Color::Reset
                {
                    assert_eq!(
                        buffer[(column, top)].fg,
                        buffer[(column, bottom)].fg,
                        "color mismatch at column {column}, rows {top}/{bottom}"
                    );
                    checked += 1;
                    break;
                }
            }
        }
        assert!(checked > 0, "no shared column found");
    }

    #[test]
    fn detailed_art_fills_the_available_area() {
        let text = render(100, 20, 0.5, 0);
        let rows: Vec<&str> = text.lines().collect();
        let takumi: usize = rows
            .iter()
            .map(|row| {
                row.chars()
                    .take(40)
                    .filter(|ch| *ch != ' ' && !ch.is_whitespace())
                    .count()
            })
            .sum();
        let right: usize = rows
            .iter()
            .map(|row| {
                row.chars()
                    .skip(43)
                    .filter(|ch| *ch != ' ' && !ch.is_whitespace())
                    .count()
            })
            .sum();
        assert!(takumi > 20, "takumi art is not detailed enough");
        assert!(right > 40, "right-side arts are not detailed enough");
    }

    #[test]
    fn art_grows_with_terminal_and_keeps_compact_mode() {
        let small = render(50, 20, 0.5, 0);
        let large = render(100, 20, 0.5, 0);
        let filled = |text: &str| {
            text.chars()
                .filter(|ch| *ch != ' ' && !ch.is_whitespace())
                .count()
        };
        let small_cells = filled(&small);
        let large_cells = filled(&large);
        assert!(small_cells > 0);
        assert!(large_cells > small_cells);
        let compact = render(30, 20, 0.5, 0);
        assert!(filled(&compact) > 0);
    }

    #[test]
    fn logo_has_no_text_or_progress_decoration() {
        let text = render(100, 20, 0.5, 3);
        assert!(!text.contains('▰'));
        assert!(!text.contains('▱'));
        assert!(!text.contains("4/8"));
        assert!(!text.contains("portable"));
        assert!(!text.contains('%'));
        assert!(!text.contains("bytes"));
    }
}
