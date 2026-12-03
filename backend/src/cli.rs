use std::ffi::OsString;

/// 入力境界。引数なしは bootstrap のみを意味する。
#[derive(Clone, Debug)]
pub struct Args {
    pub argv: Vec<OsString>,
    pub wants_js_default: bool,
    pub wants_ffmpeg_default: bool,
    pub wants_encoding_default: bool,
    pub wants_temp_paths_default: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            argv: Vec::new(),
            wants_js_default: true,
            wants_ffmpeg_default: true,
            wants_encoding_default: true,
            wants_temp_paths_default: true,
        }
    }
}

impl Args {
    pub fn parse() -> Self {
        Self::parse_from(std::env::args_os().skip(1))
    }

    /// OS が渡した argv を解釈せず保持し、ランタイム既定値の要否だけを走査する。
    /// 判定規則の単一実装は `video::DownloadRequest::from_argv`。
    pub fn parse_from<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let request = crate::video::DownloadRequest::from_argv(args);
        Self {
            argv: request.argv,
            wants_js_default: request.wants_js_default,
            wants_ffmpeg_default: request.wants_ffmpeg_default,
            wants_encoding_default: request.wants_encoding_default,
            wants_temp_paths_default: request.wants_temp_paths_default,
        }
    }
}

#[cfg(test)]
mod tests;
