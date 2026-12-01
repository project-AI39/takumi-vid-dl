use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};

/// runtime 配下の配置を一箇所で定義する。
#[derive(Clone, Debug)]
pub struct RuntimePaths {
    pub node_dir: PathBuf,
    pub ffmpeg_dir: PathBuf,
    pub ytdlp_dir: PathBuf,
    pub manifest_path: PathBuf,
}

impl RuntimePaths {
    pub const NODE: &'static str = "runtime/node";
    pub const FFMPEG: &'static str = "runtime/ffmpeg";
    pub const YTDLP: &'static str = "runtime/yt-dlp";
    pub const MANIFEST: &'static str = "runtime/manifest.json";

    pub const NODE_SEGMENT: &'static str = "node";
    pub const FFMPEG_SEGMENT: &'static str = "ffmpeg";
    pub const YTDLP_SEGMENT: &'static str = "yt-dlp";
    pub const MANIFEST_NAME: &'static str = "manifest.json";

    pub fn exe_suffix() -> &'static str {
        if cfg!(windows) {
            ".exe"
        } else {
            ""
        }
    }

    pub fn new(runtime_root: &Path) -> Self {
        Self {
            node_dir: runtime_root.join("node"),
            ffmpeg_dir: runtime_root.join("ffmpeg"),
            ytdlp_dir: runtime_root.join("yt-dlp"),
            manifest_path: runtime_root.join("manifest.json"),
        }
    }

    pub fn ytdlp_exe(&self, platform: Platform) -> PathBuf {
        let asset = ytdlp_asset(platform);
        let suffix = Self::exe_suffix();
        let name = if asset.ends_with(".exe") {
            asset.to_string()
        } else {
            format!("{asset}{suffix}")
        };
        self.ytdlp_dir.join(name)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    WindowsX64,
    WindowsArm64,
    LinuxX64,
    LinuxArm64,
    MacosX64,
    MacosArm64,
}

impl Platform {
    pub fn id(self) -> &'static str {
        match self {
            Platform::WindowsX64 => "windows-x64",
            Platform::WindowsArm64 => "windows-arm64",
            Platform::LinuxX64 => "linux-x64",
            Platform::LinuxArm64 => "linux-arm64",
            Platform::MacosX64 => "macos-x64",
            Platform::MacosArm64 => "macos-arm64",
        }
    }
}

pub(crate) fn from_os_arch(os: &str, arch: &str) -> Result<Platform> {
    match (os, arch) {
        ("windows", "x86_64") => Ok(Platform::WindowsX64),
        ("windows", "aarch64") => Ok(Platform::WindowsArm64),
        ("linux", "x86_64") => Ok(Platform::LinuxX64),
        ("linux", "aarch64") => Ok(Platform::LinuxArm64),
        ("macos", "x86_64") => Ok(Platform::MacosX64),
        ("macos", "aarch64") => Ok(Platform::MacosArm64),
        _ => Err(anyhow!("unsupported platform: os={os}, arch={arch}")),
    }
}

pub fn detect() -> Result<Platform> {
    from_os_arch(std::env::consts::OS, std::env::consts::ARCH)
}

pub fn runtime_asset(platform: Platform, tag: &str) -> String {
    format!("{}-{}.zip", tag, platform.id())
}

pub fn ytdlp_asset(platform: Platform) -> &'static str {
    match platform {
        Platform::WindowsX64 => "yt-dlp.exe",
        Platform::WindowsArm64 => "yt-dlp_arm64.exe",
        Platform::LinuxX64 => "yt-dlp_linux",
        Platform::LinuxArm64 => "yt-dlp_linux_aarch64",
        Platform::MacosX64 | Platform::MacosArm64 => "yt-dlp_macos",
    }
}
