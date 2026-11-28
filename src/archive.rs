use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component as PathComponent, Path};

use anyhow::{anyhow, bail, ensure, Context, Result};
use zip::ZipArchive;

use crate::core::layout::RuntimePaths;
use crate::core::state::Component;

#[cfg(unix)]
fn is_executable_name(name: &str) -> bool {
    matches!(
        name,
        "node" | "node.exe" | "ffmpeg" | "ffmpeg.exe" | "ffprobe" | "ffprobe.exe"
    )
}

fn component_for_path(path: &Path) -> Result<Option<Component>> {
    let text = path.to_string_lossy().replace('\\', "/");
    match text.as_str() {
        _ if text == RuntimePaths::MANIFEST => Ok(None),
        _ if text == format!("{}/ffmpeg", RuntimePaths::FFMPEG)
            || text == format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG) =>
        {
            Ok(Some(Component::Ffmpeg))
        }
        _ if text == format!("{}/ffprobe", RuntimePaths::FFMPEG)
            || text == format!("{}/ffprobe.exe", RuntimePaths::FFMPEG) =>
        {
            Ok(Some(Component::Ffprobe))
        }
        _ if text.starts_with(format!("{}/", RuntimePaths::NODE).as_str()) => {
            Ok(Some(Component::Node))
        }
        _ if text.starts_with(format!("{}/", RuntimePaths::FFMPEG).as_str()) => {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or_default();
            ensure!(
                matches!(
                    name,
                    "LICENSE.txt" | "SOURCE.md" | "THIRD_PARTY_NOTICES.txt"
                ),
                "unexpected runtime entry: {text}"
            );
            Ok(Some(Component::Ffmpeg))
        }
        _ => bail!("entry outside runtime root: {text}"),
    }
}

pub fn extract_runtime(
    archive_path: &Path,
    dest: &Path,
    changed: &HashSet<Component>,
) -> Result<()> {
    let file = File::open(archive_path).context("cannot open runtime ZIP")?;
    let mut archive = ZipArchive::new(file).context("invalid runtime ZIP")?;
    let runtime_root = dest.join("runtime");
    fs::create_dir_all(&runtime_root)?;

    for index in 0..archive.len() {
        let mut file = archive.by_index(index).context("cannot read ZIP entry")?;
        let raw_name = file.name().to_string();
        ensure!(!raw_name.contains(".."), "unsafe ZIP entry: {raw_name}");
        let relative = file
            .enclosed_name()
            .ok_or_else(|| anyhow!("unsafe ZIP entry: {raw_name}"))?
            .to_path_buf();
        let first = relative
            .components()
            .next()
            .and_then(|value| match value {
                PathComponent::Normal(name) => name.to_str(),
                _ => None,
            })
            .ok_or_else(|| anyhow!("invalid ZIP entry: {raw_name}"))?;
        ensure!(first == "runtime", "entry outside runtime root: {raw_name}");

        let component = component_for_path(&relative)?;
        let include = component.is_none()
            || component
                .map(|value| changed.contains(&value))
                .unwrap_or(false)
            || (component == Some(Component::Ffmpeg) && changed.contains(&Component::Ffprobe));
        if !include {
            continue;
        }

        let target = dest.join(&relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = File::create(&target).context("cannot create extracted file")?;
        std::io::copy(&mut file, &mut output)?;
        output.flush()?;
        drop(output);

        #[cfg(unix)]
        if component.is_some()
            && is_executable_name(
                target
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or_default(),
            )
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&target, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(())
}

fn copy_file_atomically(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir_all(
        destination
            .parent()
            .ok_or_else(|| anyhow!("destination has no parent"))?,
    )?;
    let temporary = destination.with_extension("tmp");
    let _ = fs::remove_file(&temporary);
    fs::copy(source, &temporary).with_context(|| format!("copy failed: {}", source.display()))?;
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(&temporary, destination)?;

    #[cfg(unix)]
    if is_executable_name(
        destination
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or_default(),
    ) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(destination, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

fn copy_directory_files(source: &Path, destination: &Path) -> Result<()> {
    if !source.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            copy_file_atomically(&entry.path(), &destination.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn copy_matching_files(
    source: &Path,
    destination: &Path,
    predicate: impl Fn(&str) -> bool,
) -> Result<()> {
    if !source.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.file_type()?.is_file() && predicate(&name) {
            copy_file_atomically(&entry.path(), &destination.join(&name))?;
        }
    }
    Ok(())
}

pub fn install_atomic(temp: &Path, dest: &Path, changed: &HashSet<Component>) -> Result<()> {
    let source_runtime = temp.join("runtime");
    let destination_runtime = dest.join("runtime");
    fs::create_dir_all(&destination_runtime)?;

    let manifest = source_runtime.join("manifest.json");
    if manifest.is_file() {
        copy_file_atomically(&manifest, &destination_runtime.join("manifest.json"))?;
    }

    if changed.contains(&Component::Node) {
        copy_directory_files(
            &source_runtime.join("node"),
            &destination_runtime.join("node"),
        )?;
    }

    if changed.contains(&Component::Ffmpeg) || changed.contains(&Component::Ffprobe) {
        let source_ffmpeg = source_runtime.join("ffmpeg");
        let destination_ffmpeg = destination_runtime.join("ffmpeg");
        copy_matching_files(&source_ffmpeg, &destination_ffmpeg, |name| {
            matches!(
                name,
                "LICENSE.txt" | "SOURCE.md" | "THIRD_PARTY_NOTICES.txt"
            )
        })?;
        if changed.contains(&Component::Ffmpeg) {
            copy_matching_files(&source_ffmpeg, &destination_ffmpeg, |name| {
                name.starts_with("ffmpeg")
            })?;
        }
        if changed.contains(&Component::Ffprobe) {
            copy_matching_files(&source_ffmpeg, &destination_ffmpeg, |name| {
                name.starts_with("ffprobe")
            })?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::OpenOptions;
    use std::io::Cursor;
    use std::path::PathBuf;
    use std::time::{Duration, UNIX_EPOCH};
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn make_zip(entries: &[(String, &[u8])]) -> Vec<u8> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, bytes) in entries {
            writer
                .start_file(name.as_str(), SimpleFileOptions::default())
                .unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn temp_root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "takumi-vid-dl-archive-{}-{}",
            name,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        path
    }

    fn write_zip(root: &Path, entries: &[(String, &[u8])]) -> PathBuf {
        fs::create_dir_all(root).unwrap();
        let path = root.join("source.zip");
        fs::write(&path, make_zip(entries)).unwrap();
        path
    }

    #[test]
    fn archive_extracts_only_changed_components() {
        let root = temp_root("extract");
        let zip = write_zip(
            &root,
            &[
                (RuntimePaths::MANIFEST.to_string(), b"{}"),
                (format!("{}/node.exe", RuntimePaths::NODE), b"node"),
                (format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG), b"ffmpeg"),
                (format!("{}/ffprobe.exe", RuntimePaths::FFMPEG), b"ffprobe"),
            ],
        );
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();
        extract_runtime(&zip, &root, &changed).unwrap();
        assert!(root
            .join(format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG))
            .is_file());
        assert!(!root
            .join(format!("{}/node.exe", RuntimePaths::NODE))
            .exists());
        assert!(!root
            .join(format!("{}/ffprobe.exe", RuntimePaths::FFMPEG))
            .exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn archive_rejects_paths_outside_runtime() {
        let root = temp_root("bad-path");
        let zip = write_zip(
            &root,
            &[
                (RuntimePaths::MANIFEST.to_string(), b"{}"),
                ("../evil.txt".to_string(), b"bad"),
            ],
        );
        let changed = HashSet::new();
        assert!(extract_runtime(&zip, &root, &changed).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn archive_preserves_unchanged_file_mtime() {
        let root = temp_root("mtime");
        let destination = root.join("runtime");
        fs::create_dir_all(destination.join("node")).unwrap();
        fs::create_dir_all(destination.join("ffmpeg")).unwrap();
        fs::write(destination.join("node/node.exe"), b"old-node").unwrap();
        fs::write(destination.join("ffmpeg/ffmpeg.exe"), b"old-ffmpeg").unwrap();
        let old = UNIX_EPOCH + Duration::from_secs(1_000);
        OpenOptions::new()
            .write(true)
            .open(destination.join("node/node.exe"))
            .unwrap()
            .set_modified(old)
            .unwrap();

        let temp = root.join("staged");
        fs::create_dir_all(temp.join(format!("{}/ffmpeg", RuntimePaths::FFMPEG))).unwrap();
        fs::write(
            temp.join(format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG)),
            b"new-ffmpeg",
        )
        .unwrap();
        let changed: HashSet<Component> = [Component::Ffmpeg].into_iter().collect();
        install_atomic(&temp, &root, &changed).unwrap();

        assert_eq!(
            fs::read(destination.join("ffmpeg/ffmpeg.exe")).unwrap(),
            b"new-ffmpeg"
        );
        assert_eq!(
            File::open(destination.join("node/node.exe"))
                .unwrap()
                .metadata()
                .unwrap()
                .modified()
                .unwrap(),
            old
        );
        fs::remove_dir_all(&root).unwrap();
    }
}
