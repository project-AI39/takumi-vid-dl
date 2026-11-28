mod cli_tests {
    use crate::cli::*;

    #[test]
    fn args_type_exists_without_input_interpretation() {
        let args = Args::default();
        let _ = args;
    }

    #[test]
    fn parse_from_accepts_no_arguments() {
        let args = Args::parse_from(Vec::<String>::new()).unwrap();
        assert!(!args.has_url());
        assert!(args.ytdlp_args.is_empty());
    }

    #[test]
    fn parse_from_url_only() {
        let args = Args::parse_from(["https://example.test/v".to_string()]).unwrap();
        assert_eq!(args.url.as_deref(), Some("https://example.test/v"));
        assert!(args.ytdlp_args.is_empty());
    }

    #[test]
    fn parse_from_separates_ytdlp_args() {
        let args = Args::parse_from([
            "https://example.test/v".to_string(),
            "--".to_string(),
            "--no-playlist".to_string(),
            "-o".to_string(),
            "out.mp4".to_string(),
        ])
        .unwrap();
        assert_eq!(args.ytdlp_args, ["--no-playlist", "-o", "out.mp4"]);
    }

    #[test]
    fn parse_from_rejects_missing_url() {
        assert!(Args::parse_from(["--".to_string()]).is_err());
        assert!(Args::parse_from(["".to_string()]).is_err());
    }

    #[test]
    fn parse_from_rejects_args_without_separator() {
        assert!(Args::parse_from(["https://example.test/v".to_string(), "-o".into()]).is_err());
    }

    #[test]
    fn ytdlp_argv_keeps_user_args_and_appends_url() {
        let args = ["--no-playlist".to_string(), "".to_string()];
        assert_eq!(
            ytdlp_argv("https://example.test/v", &args),
            ["--no-playlist", "", "https://example.test/v"]
        );
        assert_eq!(ytdlp_argv("url", &[]), ["url"]);
    }
}

mod video_tests {
    use crate::phase::PhaseRunner;
    use crate::video::*;

    #[test]
    fn skeleton_has_prepare_step_and_no_url() {
        let ctx = DownloadContext::default();
        assert!(ctx.request.url.is_none());
        assert!(ctx.request.ytdlp_args.is_empty());
        assert_eq!(DownloadRunner::steps(), &[DownloadStep::Prepare]);
    }
}
