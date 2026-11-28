use anyhow::{ensure, Result};

/// 将来 URL と yt-dlp 引数を保持する入力境界。この change では no-arg のみ受け付ける。
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub url: Option<String>,
    pub ytdlp_args: Vec<String>,
}

impl Args {
    pub fn parse() -> Result<Self> {
        Self::parse_from(std::env::args().skip(1))
    }

    /// argv を注入して検証する。URL の解釈はまだ行わない。
    pub fn parse_from<I, T>(args: I) -> Result<Self>
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        let extra: Vec<String> = args.into_iter().map(Into::into).collect();
        ensure!(extra.is_empty(), "引数はまだ受け付けていません");
        Ok(Self {
            url: None,
            ytdlp_args: Vec::new(),
        })
    }

    pub fn has_url(&self) -> bool {
        self.url.is_some()
    }
}

#[cfg(test)]
mod tests;
