mod app_tests {
    use std::ffi::OsString;

    use crate::app::download_request;
    use crate::cli::Args;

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
        assert_eq!(request.argv.len(), 3);
    }
}
