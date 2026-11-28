mod cli_tests {
    use crate::cli::*;

    #[test]
    fn args_type_exists_without_input_interpretation() {
        let args = Args::default();
        let _ = args;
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
