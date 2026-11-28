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
    fn parse_from_rejects_extra_arguments() {
        assert!(Args::parse_from(["url".to_string()]).is_err());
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
