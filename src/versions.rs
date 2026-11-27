use std::path::{Path, PathBuf};
use std::process::Output;

use anyhow::{anyhow, Context, Result};
use tokio::process::Command;

use crate::platform::Platform;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
    Node,
    Ffmpeg,
    Ffprobe,
    Ytdlp,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::Node => "Node.js",
            Tool::Ffmpeg => "FFmpeg",
            Tool::Ffprobe => "ffprobe",
            Tool::Ytdlp => "yt-dlp",
        }
    }

    fn args(self) -> &'static [&'static str] {
        match self {
            Tool::Node | Tool::Ytdlp => &["--version"],
            Tool::Ffmpeg | Tool::Ffprobe => &["-version"],
        }
    }
}

#[derive(Clone, Debug)]
pub struct VersionLine {
    pub tool: Tool,
    pub text: String,
}

fn executable_suffix() -> &'static str {
    if cfg!(windows) {
        ".exe"
    } else {
        ""
    }
}

pub fn tool_paths(root: &Path, platform: Platform) -> Vec<(Tool, PathBuf)> {
    let suffix = executable_suffix();
    let node = format!("node{suffix}");
    let ffmpeg = format!("ffmpeg{suffix}");
    let ffprobe = format!("ffprobe{suffix}");
    let ytdlp_asset = crate::platform::ytdlp_asset(platform);
    let ytdlp = if ytdlp_asset.ends_with(".exe") {
        ytdlp_asset.to_string()
    } else {
        format!("{ytdlp_asset}{suffix}")
    };
    let _ = platform;
    vec![
        (Tool::Node, root.join("node").join(node)),
        (Tool::Ffmpeg, root.join("ffmpeg").join(ffmpeg)),
        (Tool::Ffprobe, root.join("ffmpeg").join(ffprobe)),
        (Tool::Ytdlp, root.join("yt-dlp").join(ytdlp)),
    ]
}

fn process_output(tool: Tool, output: Output) -> Result<String> {
    if !output.status.success() {
        return Err(anyhow!(
            "{} exited with {}: {}",
            tool.name(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(first_line(
        &stdout,
        tool != Tool::Ffmpeg && tool != Tool::Ffprobe,
    ))
}

async fn run_version(tool: Tool, path: &Path) -> Result<String> {
    let output = Command::new(path)
        .args(tool.args())
        .output()
        .await
        .with_context(|| format!("cannot start {}", path.display()))?;
    process_output(tool, output)
}

pub fn first_line(output: &str, keep_all: bool) -> String {
    if keep_all {
        output
            .trim()
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string()
    } else {
        output
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("")
            .to_string()
    }
}

pub async fn check_all(root: &Path, platform: Platform) -> Result<Vec<VersionLine>> {
    let mut results = Vec::new();
    for (tool, path) in tool_paths(root, platform) {
        let text = run_version(tool, &path).await?;
        results.push(VersionLine { tool, text });
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command as StdCommand, ExitStatus};

    fn run_version_with<F>(tool: Tool, path: &Path, runner: F) -> Result<String>
    where
        F: FnOnce(&Path, &[&str]) -> Result<Output>,
    {
        let output = runner(path, tool.args())
            .with_context(|| format!("failed to execute {}", tool.name()))?;
        process_output(tool, output)
    }

    fn status(success: bool) -> ExitStatus {
        let status = if cfg!(windows) {
            StdCommand::new("cmd")
                .args(["/C", if success { "exit 0" } else { "exit 1" }])
                .status()
                .unwrap()
        } else {
            StdCommand::new("sh")
                .args(["-c", if success { "exit 0" } else { "exit 1" }])
                .status()
                .unwrap()
        };
        status
    }

    fn output(stdout: &str, success: bool) -> Output {
        Output {
            status: status(success),
            stdout: stdout.as_bytes().to_vec(),
            stderr: Vec::new(),
        }
    }

    #[test]
    fn versions_maps_four_tool_paths() {
        let paths = tool_paths(Path::new("root"), Platform::WindowsX64);
        assert_eq!(paths.len(), 4);
        assert_eq!(paths[0].0, Tool::Node);
        assert_eq!(paths[0].1, Path::new("root/node/node.exe"));
        assert_eq!(paths[1].1, Path::new("root/ffmpeg/ffmpeg.exe"));
        assert_eq!(paths[2].1, Path::new("root/ffmpeg/ffprobe.exe"));
        assert_eq!(paths[3].1, Path::new("root/yt-dlp/yt-dlp.exe"));
    }

    #[test]
    fn versions_extracts_first_line_for_ffmpeg() {
        let text = run_version_with(Tool::Ffmpeg, Path::new("ffmpeg"), |_, _| {
            Ok(output("ffmpeg version 9.0.2\nconfiguration: lots\n", true))
        })
        .unwrap();
        assert_eq!(text, "ffmpeg version 9.0.2");
    }

    #[test]
    fn versions_keeps_node_version_line() {
        let text = run_version_with(Tool::Node, Path::new("node"), |_, _| {
            Ok(output("v26.13.1\n", true))
        })
        .unwrap();
        assert_eq!(text, "v26.13.1");
    }

    #[test]
    fn versions_keeps_ytdlp_version_line() {
        let text = run_version_with(Tool::Ytdlp, Path::new("yt-dlp"), |_, _| {
            Ok(output("2026.11.24.232653\n", true))
        })
        .unwrap();
        assert_eq!(text, "2026.11.24.232653");
    }

    #[test]
    fn versions_reports_failure_with_tool_name() {
        let error = run_version_with(Tool::Ffprobe, Path::new("ffprobe"), |_, _| {
            Ok(output("", false))
        })
        .unwrap_err();
        assert!(error.to_string().contains("ffprobe"));
    }

    #[test]
    fn versions_first_line_handles_crlf() {
        assert_eq!(first_line("2026.11.24\r\n", true), "2026.11.24");
        assert_eq!(first_line("a\r\nb\r\n", false), "a");
    }
}
