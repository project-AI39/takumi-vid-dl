mod app_tests {
    use std::ffi::OsString;

    use crate::app::download_request;
    use crate::video::DownloadRequest;

    #[test]
    fn no_args_produce_no_download_request() {
        assert!(download_request(DownloadRequest::default()).is_none());
    }

    #[test]
    fn args_produce_request_with_runtime_flags() {
        let request = DownloadRequest::from_argv(["--no-playlist", "https://example.test/v"]);
        let request = download_request(request).unwrap();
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
        let request = DownloadRequest::from_argv([
            "--no-js-runtimes",
            "--ffmpeg-location=/opt/ffmpeg",
            "https://example.test/v",
        ]);
        let request = download_request(request).unwrap();
        assert!(!request.wants_js_default);
        assert!(!request.wants_ffmpeg_default);
        assert!(request.wants_encoding_default);
        assert_eq!(request.argv.len(), 3);
    }

    #[test]
    fn user_encoding_spec_is_forwarded() {
        let request = DownloadRequest::from_argv(["--encoding", "cp932", "https://example.test/v"]);
        let request = download_request(request).unwrap();
        assert!(!request.wants_encoding_default);
        assert!(request.wants_js_default);
        assert!(request.wants_ffmpeg_default);
        assert_eq!(request.argv.len(), 3);
    }
}
