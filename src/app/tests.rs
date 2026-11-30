mod app_tests {
    use std::ffi::OsString;

    use crate::app::{combine_tui_outcomes, download_output, download_request, use_tui_mode};
    use crate::cli::Args;

    #[test]
    fn bootstrap_failure_decides_tui_exit_code() {
        let ok = || Ok::<_, anyhow::Error>(());
        let err = || Err::<(), _>(anyhow::anyhow!("failed"));

        assert!(combine_tui_outcomes(ok(), ok()).is_ok());
        assert!(combine_tui_outcomes(ok(), err()).is_err());
        assert!(combine_tui_outcomes(err(), ok()).is_err());
        assert_eq!(
            combine_tui_outcomes(err(), err()).unwrap_err().to_string(),
            "failed"
        );
    }

    #[test]
    fn tui_mode_requires_no_args_and_both_streams_tty() {
        assert!(use_tui_mode(&Args::default(), true, true));
        assert!(!use_tui_mode(&Args::default(), false, true));
        assert!(!use_tui_mode(&Args::default(), true, false));
        assert!(!use_tui_mode(&Args::default(), false, false));
        let with_args = Args::parse_from(["https://example.test/v"]);
        assert!(!use_tui_mode(&with_args, true, true));
    }

    #[test]
    fn download_output_is_plain_for_both_tty_states() {
        let _: crate::ui::PlainLineSink<std::io::Stdout, std::io::Stderr> = download_output(true);
        let _: crate::ui::PlainLineSink<std::io::Stdout, std::io::Stderr> = download_output(false);
    }

    #[test]
    fn no_args_produce_no_download_request() {
        assert!(download_request(Args::default()).is_none());
    }

    #[test]
    fn args_produce_request_with_runtime_flags() {
        let args = Args::parse_from(["--no-playlist", "https://example.test/v"]);
        let request = download_request(args).unwrap();
        assert_eq!(
            request.argv,
            vec![
                OsString::from("--no-playlist"),
                OsString::from("https://example.test/v")
            ]
        );
        assert!(request.wants_js_default);
        assert!(request.wants_ffmpeg_default);
        assert!(request.wants_encoding_default);
    }

    #[test]
    fn user_runtime_specs_are_forwarded() {
        let args = Args::parse_from([
            "--no-js-runtimes",
            "--ffmpeg-location=/opt/ffmpeg",
            "https://example.test/v",
        ]);
        let request = download_request(args).unwrap();
        assert!(!request.wants_js_default);
        assert!(!request.wants_ffmpeg_default);
        assert!(request.wants_encoding_default);
        assert_eq!(request.argv.len(), 3);
    }

    #[test]
    fn user_encoding_spec_is_forwarded() {
        let args = Args::parse_from(["--encoding", "cp932", "https://example.test/v"]);
        let request = download_request(args).unwrap();
        assert!(!request.wants_encoding_default);
        assert!(request.wants_js_default);
        assert!(request.wants_ffmpeg_default);
        assert_eq!(request.argv.len(), 3);
    }
}
