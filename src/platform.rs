use anyhow::{anyhow, Result};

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

fn from_os_arch(os: &str, arch: &str) -> Result<Platform> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_runtime_platforms() {
        let tag = "runtime-v1.0.0";
        let cases = [
            (Platform::WindowsX64, "runtime-v1.0.0-windows-x64.zip"),
            (Platform::WindowsArm64, "runtime-v1.0.0-windows-arm64.zip"),
            (Platform::LinuxX64, "runtime-v1.0.0-linux-x64.zip"),
            (Platform::LinuxArm64, "runtime-v1.0.0-linux-arm64.zip"),
            (Platform::MacosX64, "runtime-v1.0.0-macos-x64.zip"),
            (Platform::MacosArm64, "runtime-v1.0.0-macos-arm64.zip"),
        ];
        for (platform, expected) in cases {
            assert_eq!(runtime_asset(platform, tag), expected);
        }
    }

    #[test]
    fn maps_all_ytdlp_assets() {
        let cases = [
            (Platform::WindowsX64, "yt-dlp.exe"),
            (Platform::WindowsArm64, "yt-dlp_arm64.exe"),
            (Platform::LinuxX64, "yt-dlp_linux"),
            (Platform::LinuxArm64, "yt-dlp_linux_aarch64"),
            (Platform::MacosX64, "yt-dlp_macos"),
            (Platform::MacosArm64, "yt-dlp_macos"),
        ];
        for (platform, expected) in cases {
            assert_eq!(ytdlp_asset(platform), expected);
        }
    }

    #[test]
    fn detects_current_platform() {
        assert!(detect().is_ok());
    }

    #[test]
    fn rejects_unsupported_platform() {
        assert!(from_os_arch("freebsd", "x86_64").is_err());
        assert!(from_os_arch("windows", "riscv64").is_err());
    }
}
