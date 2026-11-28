use anyhow::{ensure, Result};

/// URL と yt-dlp 引数を保持する入力境界。引数なしは bootstrap のみを意味する。
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub url: Option<String>,
    pub ytdlp_args: Vec<String>,
}

impl Args {
    pub fn parse() -> Result<Self> {
        Self::parse_from(std::env::args().skip(1))
    }

    /// argv を注入して解釈する。最初の引数が URL、`--` 以降が yt-dlp 引数。
    pub fn parse_from<I, T>(args: I) -> Result<Self>
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        let mut argv = args.into_iter().map(Into::into);
        let Some(url) = argv.next() else {
            return Ok(Self::default());
        };
        ensure!(!url.is_empty(), "URL が空です");
        ensure!(url != "--", "URL が指定されていません");

        let rest: Vec<String> = argv.collect();
        ensure!(
            rest.is_empty() || rest[0] == "--",
            "URL の後は -- で区切ってください"
        );
        let ytdlp_args = if rest.is_empty() {
            Vec::new()
        } else {
            rest[1..].to_vec()
        };
        Ok(Self {
            url: Some(url),
            ytdlp_args,
        })
    }

    pub fn has_url(&self) -> bool {
        self.url.is_some()
    }
}

/// yt-dlp へ渡す argv を組み立てる。ユーザー引数は順序・内容を変えず、
/// URL は yt-dlp の慣例に合わせて末尾へ置く。
pub fn ytdlp_argv(url: &str, ytdlp_args: &[String]) -> Vec<String> {
    let mut argv = ytdlp_args.to_vec();
    argv.push(url.to_string());
    argv
}

#[cfg(test)]
mod tests;
