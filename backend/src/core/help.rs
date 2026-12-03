//! yt-dlp --help のパースと OptionEntry (Tauri GUI 用)。
//!
//! 旧 `src/ui/tui/options.rs` の pure logic を移植したもの。

use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use anyhow::{Context, Result};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct OptionEntry {
    pub section: String,
    pub short: Option<String>,
    pub long: String,
    pub metavar: Option<String>,
    pub description: Vec<String>,
}

impl OptionEntry {
    pub fn label(&self) -> String {
        match &self.metavar {
            Some(metavar) => format!("--{} {}", self.long, metavar),
            None => format!("--{}", self.long),
        }
    }
}

/// yt-dlp --help のテキストをオプション項目へパースする。
pub fn parse_help(text: &str) -> Vec<OptionEntry> {
    let mut entries: Vec<OptionEntry> = Vec::new();
    let mut section = String::new();

    for raw in text.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let indent = raw.len() - raw.trim_start().len();
        let trimmed = raw.trim_end();

        if indent == 2 && trimmed.ends_with(':') {
            section = trimmed.trim().trim_end_matches(':').to_string();
            continue;
        }
        if indent == 4 && raw.trim_start().starts_with('-') {
            let body = raw.trim_start();
            let split = body
                .char_indices()
                .zip(body.char_indices().skip(1))
                .find(|((_, first), (_, second))| *first == ' ' && *second == ' ')
                .map(|((index, _), _)| index)
                .unwrap_or(body.len());
            let option_part = body[..split].trim();
            let description = body[split..].trim();

            let mut short = None;
            let mut long = None;
            let mut metavar = None;
            for token in option_part.split(", ") {
                let mut words = token.split_whitespace();
                let flag = words.next().unwrap_or("");
                let rest: Vec<&str> = words.collect();
                if let Some(value) = flag.strip_prefix("--") {
                    long = Some(value.to_string());
                    if let Some(first) = rest.first() {
                        metavar = Some(first.to_string());
                    }
                } else if flag.starts_with('-') {
                    short = Some(flag.to_string());
                }
            }
            if let Some(long) = long {
                entries.push(OptionEntry {
                    section: section.clone(),
                    short,
                    long,
                    metavar,
                    description: if description.is_empty() {
                        Vec::new()
                    } else {
                        vec![description.to_string()]
                    },
                });
            }
            continue;
        }
        if indent >= 30
            && let Some(last) = entries.last_mut()
        {
            last.description.push(trimmed.trim().to_string());
        }
    }
    entries
}

/// bootstrap 済みの yt-dlp から --help を取得する。
pub fn fetch_help(path: &Path) -> Result<String> {
    let mut cmd = Command::new(path);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let output = cmd
        .arg("--help")
        .output()
        .with_context(|| format!("cannot run --help: {}", path.display()))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_help_extracts_option() {
        let text = "General Options:\n    --help, -h    Print help\n";
        let entries = parse_help(text);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].long, "help");
        assert_eq!(entries[0].short, Some("-h".to_string()));
    }

    #[test]
    fn parse_help_handles_metavar() {
        let text = "General Options:\n    --format FORMAT    Video format\n";
        let entries = parse_help(text);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].metavar, Some("FORMAT".to_string()));
    }
}
