use std::ffi::OsString;

use std::path::Path;

use crate::core::layout::RuntimePaths;
use crate::video::*;

fn test_paths() -> RuntimePaths {
    RuntimePaths::new(Path::new("root"))
}

fn temp_root() -> &'static Path {
    Path::new("tmp-root")
}

fn os(argv: &[&str]) -> Vec<OsString> {
    argv.iter().map(OsString::from).collect()
}

fn request(argv: &[&str], js: bool, ffmpeg: bool, encoding: bool, temp: bool) -> DownloadRequest {
    DownloadRequest {
        argv: os(argv),
        wants_js_default: js,
        wants_ffmpeg_default: ffmpeg,
        wants_encoding_default: encoding,
        wants_temp_paths_default: temp,
    }
}

fn js_default(paths: &RuntimePaths) -> Vec<OsString> {
    let mut runtime = OsString::from("node:");
    runtime.push(paths.node_dir.as_os_str());
    vec![OsString::from("--js-runtimes"), runtime]
}

fn ffmpeg_default(paths: &RuntimePaths) -> Vec<OsString> {
    vec![
        OsString::from("--ffmpeg-location"),
        paths.ffmpeg_dir.clone().into_os_string(),
    ]
}

fn encoding_default() -> Vec<OsString> {
    os(&["--encoding", "utf-8"])
}

fn temp_default() -> Vec<OsString> {
    os(&["--paths", "temp:tmp-root"])
}

#[test]
fn ytdlp_argv_adds_both_runtime_defaults() {
    let paths = test_paths();
    let req = request(
        &["--no-playlist", "https://example.test/v"],
        true,
        true,
        false,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(ffmpeg_default(&paths));
    expected.extend(os(&["--no-playlist", "https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_omits_js_default_when_user_specifies() {
    let paths = test_paths();
    let req = request(
        &["--js-runtimes", "bun", "https://example.test/v"],
        false,
        true,
        false,
        false,
    );
    let mut expected = ffmpeg_default(&paths);
    expected.extend(os(&["--js-runtimes", "bun", "https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_omits_ffmpeg_default_when_user_specifies() {
    let paths = test_paths();
    let req = request(
        &["--ffmpeg-location", "/opt/ffmpeg", "https://example.test/v"],
        true,
        false,
        false,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(os(&[
        "--ffmpeg-location",
        "/opt/ffmpeg",
        "https://example.test/v",
    ]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_omits_ffmpeg_default_for_inline_form() {
    let paths = test_paths();
    let req = request(
        &["--ffmpeg-location=/opt/ffmpeg", "https://example.test/v"],
        true,
        false,
        false,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(os(&[
        "--ffmpeg-location=/opt/ffmpeg",
        "https://example.test/v",
    ]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_keeps_separator_and_later_tokens() {
    let paths = test_paths();
    let req = request(
        &["https://example.test/v", "--", "--js-runtimes"],
        true,
        true,
        true,
        false,
    );
    let mut expected = js_default(&paths);
    expected.extend(ffmpeg_default(&paths));
    expected.extend(encoding_default());
    expected.extend(os(&["https://example.test/v", "--", "--js-runtimes"]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_adds_encoding_default_when_unspecified() {
    let paths = test_paths();
    let req = request(
        &["-o", "out.mp4", "https://example.test/v"],
        false,
        false,
        true,
        false,
    );
    let mut expected = encoding_default();
    expected.extend(os(&["-o", "out.mp4", "https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_omits_encoding_default_when_user_specifies() {
    let paths = test_paths();
    let req = request(
        &["--encoding", "cp932", "https://example.test/v"],
        false,
        false,
        false,
        false,
    );
    assert_eq!(
        ytdlp_argv(&req, &paths, temp_root()),
        os(&["--encoding", "cp932", "https://example.test/v"])
    );
}

#[test]
fn ytdlp_argv_omits_encoding_default_for_inline_form() {
    let paths = test_paths();
    let req = request(
        &["--encoding=cp932", "https://example.test/v"],
        false,
        false,
        false,
        false,
    );
    assert_eq!(
        ytdlp_argv(&req, &paths, temp_root()),
        os(&["--encoding=cp932", "https://example.test/v"])
    );
}

#[test]
fn ytdlp_argv_adds_temp_paths_default_after_other_defaults() {
    let paths = test_paths();
    let req = request(&["https://example.test/v"], true, true, true, true);
    let mut expected = js_default(&paths);
    expected.extend(ffmpeg_default(&paths));
    expected.extend(encoding_default());
    expected.extend(temp_default());
    expected.extend(os(&["https://example.test/v"]));
    assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
}

#[test]
fn ytdlp_argv_omits_temp_default_when_user_specifies_temp() {
    let paths = test_paths();
    for argv in [
        vec!["--paths=temp:C:/tmp", "https://example.test/v"],
        vec!["--paths", "temp:C:/tmp", "https://example.test/v"],
        vec!["-P", "temp:C:/tmp", "https://example.test/v"],
        vec!["-Ptemp:C:/tmp", "https://example.test/v"],
    ] {
        let req = request(&argv, false, false, false, false);
        assert_eq!(ytdlp_argv(&req, &paths, temp_root()), os(&argv));
    }
}

#[test]
fn ytdlp_argv_keeps_temp_default_for_home_or_plain_paths() {
    let paths = test_paths();
    for argv in [
        vec!["--paths", "C:/out", "https://example.test/v"],
        vec!["--paths=home:C:/out", "https://example.test/v"],
    ] {
        let req = request(&argv, false, false, false, true);
        assert!(req.wants_temp_paths_default);
        let mut expected = temp_default();
        expected.extend(os(&argv));
        assert_eq!(ytdlp_argv(&req, &paths, temp_root()), expected);
    }
}

#[test]
fn masked_argv_masks_all_supported_forms() {
    let argv = os(&[
        "-u",
        "USER",
        "-p",
        "PASS",
        "--username=EQUSER",
        "--password=EQPASS",
        "--video-password",
        "VIDEO",
        "--ap-username=APUSER",
        "--ap-password",
        "APPASS",
        "-uMERGED",
        "-p=MERGED_EQ",
        "--url",
    ]);
    let original = argv.clone();
    let masked = masked_argv(&argv);
    let masked_text: Vec<String> = masked
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(masked_text[1], "PRIVATE");
    assert_eq!(masked_text[3], "PRIVATE");
    assert_eq!(masked_text[4], "--username=PRIVATE");
    assert_eq!(masked_text[5], "--password=PRIVATE");
    assert_eq!(masked_text[7], "PRIVATE");
    assert_eq!(masked_text[8], "--ap-username=PRIVATE");
    assert_eq!(masked_text[10], "PRIVATE");
    assert_eq!(masked_text[11], "-uPRIVATE");
    assert_eq!(masked_text[12], "-p=PRIVATE");
    assert_eq!(masked_text[13], "--url");
    for secret in [
        "USER",
        "PASS",
        "EQUSER",
        "EQPASS",
        "VIDEO",
        "APUSER",
        "APPASS",
        "MERGED",
        "MERGED_EQ",
    ] {
        assert!(
            !masked_text.iter().any(|item| item.contains(secret)),
            "{secret}"
        );
    }
    assert_eq!(argv, original);
}

#[test]
fn masked_argv_stops_at_separator() {
    let argv = os(&["--password", "SECRET", "--", "--password", "PLAIN"]);
    let masked = masked_argv(&argv);
    let masked_text: Vec<String> = masked
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        masked_text,
        ["--password", "PRIVATE", "--", "--password", "PLAIN"]
    );
}

#[test]
fn from_argv_detects_user_specs() {
    let req = DownloadRequest::from_argv(["--js-runtimes", "bun", "https://example.test/v"]);
    assert!(!req.wants_js_default);
    assert!(req.wants_ffmpeg_default);
    assert!(req.wants_encoding_default);
    assert!(req.wants_temp_paths_default);

    let req = DownloadRequest::from_argv(["--ffmpeg-location=/opt/ffmpeg"]);
    assert!(req.wants_js_default);
    assert!(!req.wants_ffmpeg_default);

    let req = DownloadRequest::from_argv(["https://example.test/v", "--", "--encoding"]);
    assert!(req.wants_encoding_default);

    let req = DownloadRequest::from_argv(["--paths=temp:C:/tmp"]);
    assert!(!req.wants_temp_paths_default);
    let req = DownloadRequest::from_argv(["--paths", "home:C:/out"]);
    assert!(req.wants_temp_paths_default);
    let req =
        DownloadRequest::from_argv(["https://example.test/v", "--", "--paths", "temp:C:/tmp"]);
    assert!(req.wants_temp_paths_default);
}

#[test]
fn from_argv_accepts_no_arguments() {
    let req = DownloadRequest::from_argv(Vec::<OsString>::new());
    assert!(req.argv.is_empty());
    assert!(req.wants_js_default);
    assert!(req.wants_ffmpeg_default);
    assert!(req.wants_encoding_default);
    assert!(req.wants_temp_paths_default);
}

#[test]
fn from_argv_keeps_argv_verbatim() {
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
    let req = DownloadRequest::from_argv(argv.clone());
    assert_eq!(req.argv, argv);
    assert!(req.wants_js_default);
    assert!(req.wants_ffmpeg_default);
    assert!(req.wants_encoding_default);
}

#[test]
fn from_argv_detects_js_runtime_specs() {
    for spec in ["--js-runtimes", "--js-runtimes=bun", "--no-js-runtimes"] {
        let req = DownloadRequest::from_argv([spec, "https://example.test/v"]);
        assert!(!req.wants_js_default, "{spec}");
        assert!(req.wants_ffmpeg_default, "{spec}");
        assert!(req.wants_encoding_default, "{spec}");
        assert_eq!(req.argv[0], OsString::from(spec));
    }
}

#[test]
fn from_argv_detects_ffmpeg_location_specs() {
    for spec in ["--ffmpeg-location", "--ffmpeg-location=/opt/ffmpeg"] {
        let req = DownloadRequest::from_argv([spec, "https://example.test/v"]);
        assert!(!req.wants_ffmpeg_default, "{spec}");
        assert!(req.wants_js_default, "{spec}");
        assert!(req.wants_encoding_default, "{spec}");
        assert_eq!(req.argv[0], OsString::from(spec));
    }
}

#[test]
fn from_argv_detects_encoding_specs() {
    for spec in ["--encoding", "--encoding=cp932"] {
        let req = DownloadRequest::from_argv([spec, "https://example.test/v"]);
        assert!(!req.wants_encoding_default, "{spec}");
        assert!(req.wants_js_default, "{spec}");
        assert!(req.wants_ffmpeg_default, "{spec}");
        assert_eq!(req.argv[0], OsString::from(spec));
    }
}

#[test]
fn from_argv_detects_temp_paths_specs() {
    for spec in ["--paths=temp:C:/tmp", "-Ptemp:C:/tmp"] {
        let req = DownloadRequest::from_argv([spec, "https://example.test/v"]);
        assert!(!req.wants_temp_paths_default, "{spec}");
        assert_eq!(req.argv[0], OsString::from(spec));
    }
    let req = DownloadRequest::from_argv(["--paths", "temp:C:/tmp", "https://example.test/v"]);
    assert!(!req.wants_temp_paths_default);
    let req = DownloadRequest::from_argv(["--paths", "home:C:/out", "https://example.test/v"]);
    assert!(req.wants_temp_paths_default);
}

#[test]
fn from_argv_stops_scan_at_separator() {
    let req = DownloadRequest::from_argv([
        "https://example.test/v",
        "--",
        "--js-runtimes",
        "--ffmpeg-location",
        "--encoding",
    ]);
    assert!(req.wants_js_default);
    assert!(req.wants_ffmpeg_default);
    assert!(req.wants_encoding_default);
    assert_eq!(req.argv.len(), 5);
}

#[test]
fn from_argv_preserves_invalid_unicode() {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let bad = OsString::from_vec(vec![b'-', b'o', b' ', 0xff]);
        let req = DownloadRequest::from_argv([bad.clone()]);
        assert_eq!(req.argv, vec![bad]);
        assert!(req.wants_js_default);
        assert!(req.wants_ffmpeg_default);
        assert!(req.wants_encoding_default);
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let bad = OsString::from_wide(&[0xd800]);
        let req = DownloadRequest::from_argv([bad.clone()]);
        assert_eq!(req.argv, vec![bad]);
        assert!(req.wants_js_default);
        assert!(req.wants_ffmpeg_default);
        assert!(req.wants_encoding_default);
    }
}

#[test]
fn command_display_contains_defaults_and_masks_secrets() {
    let paths = test_paths();
    let exe = paths.ytdlp_exe(crate::core::layout::Platform::WindowsX64);
    let req = request(
        &["--password", "SECRET", "https://example.test/v"],
        true,
        true,
        true,
        true,
    );
    let argv = ytdlp_argv(&req, &paths, temp_root());
    let text = command_display(&exe, &argv);
    assert!(text.contains("--js-runtimes"));
    assert!(text.contains("--ffmpeg-location"));
    assert!(text.contains("--encoding"));
    assert!(text.contains("utf-8"));
    assert!(text.contains("--paths"));
    assert!(text.contains("temp:tmp-root"));
    assert!(text.contains("PRIVATE"));
    assert!(!text.contains("SECRET"));
    assert!(text.contains("https://example.test/v"));
}
