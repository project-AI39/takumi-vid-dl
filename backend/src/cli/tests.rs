mod cli_tests {
    use std::ffi::OsString;

    use crate::cli::*;

    #[test]
    fn parse_from_accepts_no_arguments() {
        let args = Args::parse_from(Vec::<OsString>::new());
        assert!(args.argv.is_empty());
        assert!(args.wants_js_default);
        assert!(args.wants_ffmpeg_default);
        assert!(args.wants_encoding_default);
    }

    #[test]
    fn parse_from_keeps_argv_verbatim() {
        let argv: Vec<OsString> = [
            "--no-playlist",
            "-o",
            "out.mp4",
            "--",
            "https://example.test/v",
        ]
        .iter()
        .map(OsString::from)
        .collect();
        let args = Args::parse_from(argv.clone());
        assert_eq!(args.argv, argv);
        assert!(args.wants_js_default);
        assert!(args.wants_ffmpeg_default);
        assert!(args.wants_encoding_default);
    }

    #[test]
    fn parse_from_detects_js_runtime_specs() {
        for spec in ["--js-runtimes", "--js-runtimes=bun", "--no-js-runtimes"] {
            let args = Args::parse_from([spec, "https://example.test/v"]);
            assert!(!args.wants_js_default, "{spec}");
            assert!(args.wants_ffmpeg_default, "{spec}");
            assert!(args.wants_encoding_default, "{spec}");
            assert_eq!(args.argv[0], OsString::from(spec));
        }
    }

    #[test]
    fn parse_from_detects_ffmpeg_location_specs() {
        for spec in ["--ffmpeg-location", "--ffmpeg-location=/opt/ffmpeg"] {
            let args = Args::parse_from([spec, "https://example.test/v"]);
            assert!(!args.wants_ffmpeg_default, "{spec}");
            assert!(args.wants_js_default, "{spec}");
            assert!(args.wants_encoding_default, "{spec}");
            assert_eq!(args.argv[0], OsString::from(spec));
        }
    }

    #[test]
    fn parse_from_detects_encoding_specs() {
        for spec in ["--encoding", "--encoding=cp932"] {
            let args = Args::parse_from([spec, "https://example.test/v"]);
            assert!(!args.wants_encoding_default, "{spec}");
            assert!(args.wants_js_default, "{spec}");
            assert!(args.wants_ffmpeg_default, "{spec}");
            assert_eq!(args.argv[0], OsString::from(spec));
        }
    }

    #[test]
    fn parse_from_detects_temp_paths_specs() {
        for spec in ["--paths=temp:C:/tmp", "-Ptemp:C:/tmp"] {
            let args = Args::parse_from([spec, "https://example.test/v"]);
            assert!(!args.wants_temp_paths_default, "{spec}");
            assert_eq!(args.argv[0], OsString::from(spec));
        }
        let args = Args::parse_from(["--paths", "temp:C:/tmp", "https://example.test/v"]);
        assert!(!args.wants_temp_paths_default);
        let args = Args::parse_from(["--paths", "home:C:/out", "https://example.test/v"]);
        assert!(args.wants_temp_paths_default);
    }

    #[test]
    fn parse_from_stops_scan_at_separator() {
        let args = Args::parse_from([
            "https://example.test/v",
            "--",
            "--js-runtimes",
            "--ffmpeg-location",
            "--encoding",
        ]);
        assert!(args.wants_js_default);
        assert!(args.wants_ffmpeg_default);
        assert!(args.wants_encoding_default);
        assert_eq!(args.argv.len(), 5);
    }

    #[test]
    fn parse_from_preserves_invalid_unicode() {
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let bad = OsString::from_vec(vec![b'-', b'o', b' ', 0xff]);
            let args = Args::parse_from([bad.clone()]);
            assert_eq!(args.argv, vec![bad]);
            assert!(args.wants_js_default);
            assert!(args.wants_ffmpeg_default);
            assert!(args.wants_encoding_default);
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            let bad = OsString::from_wide(&[0xd800]);
            let args = Args::parse_from([bad.clone()]);
            assert_eq!(args.argv, vec![bad]);
            assert!(args.wants_js_default);
            assert!(args.wants_ffmpeg_default);
            assert!(args.wants_encoding_default);
        }
    }
}
