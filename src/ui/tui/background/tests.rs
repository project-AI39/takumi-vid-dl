mod background_tests {
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    use ratatui::Terminal;

    use crate::ui::tui::background::{caustic_intensity, render_background};

    #[test]
    fn intensity_depends_only_on_normalized_coordinates() {
        let a = caustic_intensity(0.25, 0.5, 1.0);
        let b = caustic_intensity(0.25, 0.5, 1.0);
        assert_eq!(a, b);
        assert!(a >= 0.0 && a <= 1.0);
    }

    #[test]
    fn phase_changes_the_pattern() {
        let first = caustic_intensity(0.37, 0.42, 0.0);
        let later = caustic_intensity(0.37, 0.42, 1.5);
        assert_ne!(first, later);
    }

    #[test]
    fn phase_step_is_small_enough_for_smooth_motion() {
        let first = caustic_intensity(0.37, 0.42, 0.0);
        let next = caustic_intensity(0.37, 0.42, 0.05);
        let distance = (first - next).abs();
        assert!(
            distance < 0.2,
            "phase step causes a visible jump: {distance}"
        );
    }

    #[test]
    fn background_uses_half_blocks_with_dark_cyan_colors() {
        let backend = TestBackend::new(120, 40);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| render_background(frame, frame.area(), 0))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let cell = &buffer[(2, 2)];
        assert_eq!(cell.symbol(), "▀");
        match (cell.fg, cell.bg) {
            (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => {
                assert!(r1 <= 60 && g1 <= 90 && b1 <= 95, "fg too bright");
                assert!(r2 <= 60 && g2 <= 90 && b2 <= 95, "bg too bright");
                assert!(g1 >= r1 && b1 >= g1, "fg is not cyan-ish");
                assert!(g2 >= r2 && b2 >= g2, "bg is not cyan-ish");
            }
            other => panic!("unexpected colors: {other:?}"),
        }
    }
}
