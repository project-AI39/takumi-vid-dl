use std::ffi::{OsStr, OsString};

/// 入力境界。引数なしは bootstrap のみを意味する。
#[derive(Clone, Debug)]
pub struct Args {
    pub argv: Vec<OsString>,
    pub wants_js_default: bool,
    pub wants_ffmpeg_default: bool,
    pub wants_encoding_default: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            argv: Vec::new(),
            wants_js_default: true,
            wants_ffmpeg_default: true,
            wants_encoding_default: true,
        }
    }
}

impl Args {
    pub fn parse() -> Self {
        Self::parse_from(std::env::args_os().skip(1))
    }

    /// OS が渡した argv を解釈せず保持し、ランタイム既定値の要否だけを走査する。
    pub fn parse_from<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let argv: Vec<OsString> = args.into_iter().map(Into::into).collect();
        let mut wants_js_default = true;
        let mut wants_ffmpeg_default = true;
        let mut wants_encoding_default = true;

        for arg in &argv {
            if arg.as_os_str() == OsStr::new("--") {
                break;
            }
            let text = arg.to_string_lossy();
            if text == "--js-runtimes"
                || text.starts_with("--js-runtimes=")
                || text == "--no-js-runtimes"
            {
                wants_js_default = false;
            }
            if text == "--ffmpeg-location" || text.starts_with("--ffmpeg-location=") {
                wants_ffmpeg_default = false;
            }
            if text == "--encoding" || text.starts_with("--encoding=") {
                wants_encoding_default = false;
            }
        }

        Self {
            argv,
            wants_js_default,
            wants_ffmpeg_default,
            wants_encoding_default,
        }
    }
}

#[cfg(test)]
mod tests;
