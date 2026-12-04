use std::ffi::{OsStr, OsString};

use std::path::Path;

use anyhow::{Result, ensure};

use crate::core::layout::RuntimePaths;
use crate::core::output::LineSink;
use crate::infra::paths::Workspace;
use crate::infra::{fs_setup, process};

/// yt-dlp へ渡す argv と、ランタイム既定値の要否を保持する入力。
#[derive(Clone, Debug)]
pub struct DownloadRequest {
    pub argv: Vec<OsString>,
    pub wants_js_default: bool,
    pub wants_ffmpeg_default: bool,
    pub wants_encoding_default: bool,
    pub wants_temp_paths_default: bool,
}

impl Default for DownloadRequest {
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

/// `--` 区切りを意識した argv 走査。`from_argv` と `masked_argv` で共用する。
/// `--` 自体は token として返し、以後 `stopped()` が真になる。
/// `--paths` / `-P` の値取り出しは `take_next_raw()` で行い、区切り解釈をしない。
pub(crate) struct ArgScanner<'a> {
    args: &'a [OsString],
    pos: usize,
    stopped: bool,
}

impl<'a> ArgScanner<'a> {
    pub fn new(args: &'a [OsString]) -> Self {
        Self {
            args,
            pos: 0,
            stopped: false,
        }
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }

    pub fn next_token(&mut self) -> Option<&'a OsString> {
        if self.pos >= self.args.len() {
            return None;
        }
        let arg = &self.args[self.pos];
        self.pos += 1;
        if !self.stopped && arg.as_os_str() == OsStr::new("--") {
            self.stopped = true;
        }
        Some(arg)
    }

    pub fn take_next_raw(&mut self) -> Option<&'a OsString> {
        if self.pos >= self.args.len() {
            return None;
        }
        let arg = &self.args[self.pos];
        self.pos += 1;
        Some(arg)
    }
}

/// `--paths` / `-P` の4形から temp 値を取り出す。該当なしは `None`。
/// 値が必要な形（`--paths` / `-P` 単独）のときだけ `take_next` を呼ぶ。
fn temp_value(text: &str, take_next: impl FnOnce() -> Option<String>) -> Option<String> {
    if let Some(value) = text.strip_prefix("--paths=") {
        return Some(value.to_string());
    }
    if text == "--paths" || text == "-P" {
        return take_next();
    }
    if let Some(value) = text.strip_prefix("-P").filter(|_| !text.starts_with("--")) {
        return Some(value.to_string());
    }
    None
}

impl DownloadRequest {
    /// 環境引数から入力を組み立てる。引数なしは bootstrap のみを意味する。
    pub fn parse() -> Self {
        Self::from_argv(std::env::args_os().skip(1))
    }

    /// OS が渡した argv を解釈せず保持し、ランタイム既定値の要否だけを走査する。
    /// 判定規則の単一実装。検出は最初の `--` までに限る。
    pub fn from_argv<I, T>(args: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString>,
    {
        let argv: Vec<OsString> = args.into_iter().map(Into::into).collect();
        let mut wants_js_default = true;
        let mut wants_ffmpeg_default = true;
        let mut wants_encoding_default = true;
        let mut wants_temp_paths_default = true;
        let mut scanner = ArgScanner::new(&argv);

        while let Some(arg) = scanner.next_token() {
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

            // --paths / -P は home と temp を併用できる。temp が明示された時だけ既定を止める。
            let temp_value = temp_value(&text, || {
                scanner
                    .take_next_raw()
                    .map(|value| value.to_string_lossy().into_owned())
            });
            if temp_value.is_some_and(|value| value.contains("temp:")) {
                wants_temp_paths_default = false;
            }
        }

        Self {
            argv,
            wants_js_default,
            wants_ffmpeg_default,
            wants_encoding_default,
            wants_temp_paths_default,
        }
    }
}

/// yt-dlp へ渡す argv を組み立てる。ユーザー引数は順序・内容を変えず、
/// ランタイム既定値は前方にだけ追加する。
pub fn ytdlp_argv(
    request: &DownloadRequest,
    paths: &RuntimePaths,
    temp_root: &Path,
) -> Vec<OsString> {
    let mut argv = Vec::new();
    if request.wants_js_default {
        argv.push(OsString::from("--js-runtimes"));
        let mut runtime = OsString::from("node:");
        runtime.push(paths.node_dir.as_os_str());
        argv.push(runtime);
    }
    if request.wants_ffmpeg_default {
        argv.push(OsString::from("--ffmpeg-location"));
        argv.push(paths.ffmpeg_dir.clone().into_os_string());
    }
    if request.wants_encoding_default {
        argv.push(OsString::from("--encoding"));
        argv.push(OsString::from("utf-8"));
    }
    if request.wants_temp_paths_default {
        argv.push(OsString::from("--paths"));
        let mut temp = OsString::from("temp:");
        temp.push(temp_root.as_os_str());
        argv.push(temp);
    }
    argv.extend(request.argv.iter().cloned());
    argv
}

const PRIVATE: &str = "PRIVATE";
const MASKED_EXACT: [&str; 7] = [
    "-u",
    "-p",
    "--username",
    "--password",
    "--video-password",
    "--ap-username",
    "--ap-password",
];
const MASKED_PREFIX: [&str; 5] = [
    "--username=",
    "--password=",
    "--video-password=",
    "--ap-username=",
    "--ap-password=",
];

/// 表示用 argv だけをマスクする。実行用 argv は変更しない。
pub fn masked_argv(argv: &[OsString]) -> Vec<OsString> {
    let mut out = Vec::with_capacity(argv.len());
    let mut scanner = ArgScanner::new(argv);

    while let Some(arg) = scanner.next_token() {
        if scanner.stopped() && arg.as_os_str() != OsStr::new("--") {
            out.push(arg.clone());
            continue;
        }
        if arg.as_os_str() == OsStr::new("--") {
            out.push(arg.clone());
            continue;
        }

        let text = arg.to_string_lossy();
        if MASKED_EXACT.contains(&text.as_ref()) {
            out.push(arg.clone());
            if scanner.take_next_raw().is_some() {
                out.push(OsString::from(PRIVATE));
            }
            continue;
        }

        let mut masked = None;
        if let Some(prefix) = MASKED_PREFIX
            .iter()
            .find(|prefix| text.starts_with(**prefix))
        {
            let mut value = OsString::from(prefix.to_string());
            value.push(PRIVATE);
            masked = Some(value);
        } else {
            for short in ["-u", "-p"] {
                if let Some(rest) = text.strip_prefix(short)
                    && !rest.is_empty()
                {
                    let mut value = OsString::from(short);
                    if rest.starts_with('=') {
                        value.push("=");
                    }
                    value.push(PRIVATE);
                    masked = Some(value);
                    break;
                }
            }
        }
        out.push(masked.unwrap_or_else(|| arg.clone()));
    }
    out
}

fn quote_token(text: &str) -> String {
    if text.is_empty() || text.chars().any(char::is_whitespace) {
        format!("\"{}\"", text.replace('"', "\\\""))
    } else {
        text.to_string()
    }
}

/// 実際に起動する yt-dlp のコマンドを表示用文字列にする（全文・マスク済み）。
pub fn command_display(path: &Path, argv: &[OsString]) -> String {
    let mut parts = vec![quote_token(&path.as_os_str().to_string_lossy())];
    for arg in masked_argv(argv) {
        parts.push(quote_token(&arg.to_string_lossy()));
    }
    parts.join(" ")
}

/// 配置済み yt-dlp を直接起動し、終了ステータスを返す。
///
/// 準備（配置確認・argv 構築・PATH 構築）と実行（子プロセス起動）を内部の 2 ステップで行う。
/// 非ゼロ終了は `Err` ではなく `Ok(ExitStatus)` で返し、エラー理由の生成と
/// `DownloadFinished` の発行は呼び出し側（`app`）が行う。
/// temp所有: prepare→run→clearを内部で完結する。
pub async fn execute(
    request: &DownloadRequest,
    workspace: &Workspace,
    lines: &dyn LineSink,
) -> Result<std::process::ExitStatus> {
    let path = workspace.paths.ytdlp_exe(workspace.platform);
    ensure!(
        path.is_file(),
        "yt-dlp が配置されていません: {}",
        path.display()
    );
    fs_setup::prepare_task_temp(workspace)?;
    let argv = ytdlp_argv(request, &workspace.paths, &workspace.task_temp_root);
    let path_env = process::yt_dlp_path_env(&workspace.paths)?;
    let result = process::run_ytdlp(&path, &argv, &path_env, lines).await;
    fs_setup::clear_task_temp(workspace);
    result
}

#[cfg(test)]
mod tests;
