use anyhow::{ensure, Result};

/// 将来 URL と yt-dlp 引数を保持する入力境界。この change では no-arg のみ受け付ける。
#[derive(Clone, Debug, Default)]
pub struct Args {}

impl Args {
    pub fn parse() -> Result<Self> {
        let extra: Vec<String> = std::env::args().skip(1).collect();
        ensure!(extra.is_empty(), "引数はまだ受け付けていません");
        Ok(Self {})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_type_exists_without_input_interpretation() {
        let args = Args::default();
        let _ = args;
    }
}
