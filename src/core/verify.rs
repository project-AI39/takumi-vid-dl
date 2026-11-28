use std::collections::HashMap;

use anyhow::{anyhow, ensure, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::core::state::Component;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ToolVersions {
    pub node: String,
    pub ffmpeg: String,
    pub ffprobe: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PlatformInfo {
    pub archive: String,
    pub size_bytes: u64,
    pub sha256: String,
    pub runtime_manifest_sha256: Option<String>,
    pub tools: ToolVersions,
}

#[derive(Clone, Debug, Deserialize)]
pub struct AggregateManifest {
    pub platforms: HashMap<String, PlatformInfo>,
}

pub fn format_hash(bytes: impl AsRef<[u8]>) -> String {
    let mut text = String::with_capacity(bytes.as_ref().len() * 2);
    for byte in bytes.as_ref() {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format_hash(Sha256::digest(bytes))
}

pub fn parse_sha256sums(text: &str) -> Result<HashMap<String, String>> {
    let mut sums = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts
            .next()
            .ok_or_else(|| anyhow!("missing hash in checksum line: {line}"))?;
        let name = parts
            .next()
            .ok_or_else(|| anyhow!("missing filename in checksum line: {line}"))?;
        ensure!(
            parts.next().is_none(),
            "too many fields in checksum line: {line}"
        );
        ensure!(hash.len() == 64, "invalid SHA-256 length in line: {line}");
        ensure!(
            hash.bytes().all(|c| c.is_ascii_hexdigit()),
            "invalid SHA-256 characters in line: {line}"
        );
        sums.insert(name.to_string(), hash.to_ascii_lowercase());
    }
    ensure!(!sums.is_empty(), "checksum file contains no entries");
    Ok(sums)
}

pub fn verify_hash(bytes: &[u8], expected: &str) -> Result<()> {
    let actual = sha256_hex(bytes);
    ensure!(
        actual == expected.to_ascii_lowercase(),
        "SHA-256 mismatch: expected {expected}, got {actual}"
    );
    Ok(())
}

pub fn validate_manifest(
    manifest: &AggregateManifest,
    platform: &str,
    bytes: &[u8],
) -> Result<ToolVersions> {
    validate_manifest_info(manifest, platform, bytes.len() as u64, &sha256_hex(bytes))
}

pub fn validate_manifest_info(
    manifest: &AggregateManifest,
    platform: &str,
    size: u64,
    hash: &str,
) -> Result<ToolVersions> {
    let info = manifest
        .platforms
        .get(platform)
        .with_context(|| format!("platform missing from manifest: {platform}"))?;
    ensure!(
        size == info.size_bytes,
        "size mismatch for {platform}: expected {}, got {}",
        info.size_bytes,
        size
    );
    ensure!(
        hash.eq_ignore_ascii_case(&info.sha256),
        "SHA-256 mismatch: expected {}, got {}",
        info.sha256,
        hash
    );
    ensure!(
        !info.tools.node.is_empty(),
        "manifest node version is empty"
    );
    ensure!(
        !info.tools.ffmpeg.is_empty(),
        "manifest ffmpeg version is empty"
    );
    ensure!(
        !info.tools.ffprobe.is_empty(),
        "manifest ffprobe version is empty"
    );
    if let Some(hash) = &info.runtime_manifest_sha256 {
        ensure!(!hash.is_empty(), "manifest runtime hash is empty");
    }
    Ok(info.tools.clone())
}

/// ローカルとリモートの tool version を比較し、更新対象を返す。
pub fn compare_components(local: &ToolVersions, remote: &ToolVersions) -> Vec<Component> {
    let mut changed = Vec::new();
    if local.node != remote.node {
        changed.push(Component::Node);
    }
    if local.ffmpeg != remote.ffmpeg {
        changed.push(Component::Ffmpeg);
    }
    if local.ffprobe != remote.ffprobe {
        changed.push(Component::Ffprobe);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::state::Component;

    #[test]
    fn computes_known_sha256() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parses_checksum_lines() {
        let text = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  a.zip\n\
                    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  b.zip\n";
        let sums = parse_sha256sums(text).unwrap();
        assert_eq!(sums.get("a.zip").unwrap(), &"a".repeat(64));
        assert_eq!(sums.get("b.zip").unwrap(), &"b".repeat(64));
    }

    #[test]
    fn rejects_bad_checksum_lines() {
        assert!(parse_sha256sums("abc  a.zip").is_err());
        assert!(parse_sha256sums("").is_err());
    }

    #[test]
    fn verifies_hash_and_detects_tampering() {
        let expected = sha256_hex(b"payload");
        assert!(verify_hash(b"payload", &expected).is_ok());
        assert!(verify_hash(b"tampered", &expected).is_err());
    }

    fn manifest_json(sha256: &str, size: usize) -> String {
        format!(
            r#"{{
              "platforms": {{
                "windows-x64": {{
                  "archive": "runtime-v1.0.0-windows-x64.zip",
                  "size_bytes": {size},
                  "sha256": "{sha256}",
                  "runtime_manifest_sha256": "abc",
                  "tools": {{ "node": "v26.13.1", "ffmpeg": "9.0.2", "ffprobe": "9.0.2" }}
                }}
              }}
            }}"#
        )
    }

    #[test]
    fn validates_manifest_success_and_failure() {
        let bytes = b"payload";
        let sha = sha256_hex(bytes);
        let manifest: AggregateManifest =
            serde_json::from_str(&manifest_json(&sha, bytes.len())).unwrap();
        let tools = validate_manifest(&manifest, "windows-x64", bytes).unwrap();
        assert_eq!(tools.node, "v26.13.1");

        let bad: AggregateManifest =
            serde_json::from_str(&manifest_json(&"0".repeat(64), bytes.len())).unwrap();
        assert!(validate_manifest(&bad, "windows-x64", bytes).is_err());
    }

    #[test]
    fn verify_only_ffmpeg_needs_update() {
        let local = ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.1".into(),
            ffprobe: "9.0.2".into(),
        };
        let remote = ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.2".into(),
            ffprobe: "9.0.2".into(),
        };
        assert_eq!(compare_components(&local, &remote), vec![Component::Ffmpeg]);
    }

    #[test]
    fn verify_all_components_current() {
        let tools = ToolVersions {
            node: "v26.13.1".into(),
            ffmpeg: "9.0.2".into(),
            ffprobe: "9.0.2".into(),
        };
        assert!(compare_components(&tools, &tools).is_empty());
    }
}
