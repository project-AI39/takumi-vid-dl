use std::path::PathBuf;
use std::process::Output;

use anyhow::{anyhow, Result};

use crate::core::layout::Platform;
use crate::core::layout::RuntimePaths;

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

    pub(crate) fn args(self) -> &'static [&'static str] {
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

pub fn tool_paths(runtime: &RuntimePaths, platform: Platform) -> Vec<(Tool, PathBuf)> {
    let suffix = executable_suffix();
    vec![
        (Tool::Node, runtime.node_dir.join(format!("node{suffix}"))),
        (
            Tool::Ffmpeg,
            runtime.ffmpeg_dir.join(format!("ffmpeg{suffix}")),
        ),
        (
            Tool::Ffprobe,
            runtime.ffmpeg_dir.join(format!("ffprobe{suffix}")),
        ),
        (Tool::Ytdlp, runtime.ytdlp_exe(platform)),
    ]
}

pub(crate) fn process_output(tool: Tool, output: Output) -> Result<String> {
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
