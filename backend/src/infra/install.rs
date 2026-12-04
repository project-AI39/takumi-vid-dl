use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Component as PathComponent, Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail, ensure};
use zip::ZipArchive;

use crate::core::state::Component;

#[cfg(unix)]
fn is_executable_name(name: &str) -> bool {
    matches!(
        name,
        "node" | "node.exe" | "ffmpeg" | "ffmpeg.exe" | "ffprobe" | "ffprobe.exe"
    )
}

fn component_for_path(path: &Path) -> Result<Option<Component>> {
    let mut components = path.components();
    let first = components.next();
    match first {
        Some(PathComponent::Normal(name)) if name == "runtime" => {}
        _ => bail!("entry outside runtime root: {}", path.display()),
    }
    let second = match components.next() {
        Some(PathComponent::Normal(name)) => name.to_string_lossy().to_string(),
        _ => bail!("entry outside runtime root: {}", path.display()),
    };

    if second == "manifest.json" && components.next().is_none() {
        return Ok(None);
    }
    if second == "node" {
        if components.next().is_none() {
            bail!("entry outside runtime root: {}", path.display());
        }
        return Ok(Some(Component::Node));
    }
    if second == "ffmpeg" {
        if components.next().is_none() {
            bail!("entry outside runtime root: {}", path.display());
        }
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if name == "ffmpeg"
            || name == "ffmpeg.exe"
            || name.starts_with("ffmpeg")
            || matches!(
                name,
                "LICENSE.txt" | "SOURCE.md" | "THIRD_PARTY_NOTICES.txt"
            )
        {
            return Ok(Some(Component::Ffmpeg));
        }
        if name == "ffprobe" || name == "ffprobe.exe" || name.starts_with("ffprobe") {
            return Ok(Some(Component::Ffprobe));
        }
        bail!("unexpected runtime entry: {}", path.display());
    }
    bail!("entry outside runtime root: {}", path.display())
}

pub fn extract_runtime(
    archive_path: &Path,
    dest: &Path,
    changed: &HashSet<Component>,
) -> Result<()> {
    const MAX_FILES: usize = 10_000;
    const MAX_TOTAL_BYTES: u64 = 2_000_000_000;
    let file = File::open(archive_path).context("cannot open runtime ZIP")?;
    let mut archive = ZipArchive::new(file).context("invalid runtime ZIP")?;
    anyhow::ensure!(
        archive.len() <= MAX_FILES,
        "runtime ZIP has too many entries: {}",
        archive.len()
    );
    let runtime_root = dest.join("runtime");
    fs::create_dir_all(&runtime_root)?;

    let mut total: u64 = 0;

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
        let copied = std::io::copy(&mut file, &mut output)?;
        output.flush()?;
        drop(output);
        total = total.saturating_add(copied);
        anyhow::ensure!(
            total <= MAX_TOTAL_BYTES,
            "runtime ZIP is too large: {total} bytes"
        );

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

fn temporary_path(run_temp_root: &Path, destination: &Path) -> PathBuf {
    let file = destination
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    let parent = destination
        .parent()
        .and_then(Path::file_name)
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_default();
    let name = if parent.is_empty() {
        file.into_owned()
    } else {
        format!("{parent}_{file}")
    };
    run_temp_root.join(format!("{name}.tmp"))
}

fn copy_file_atomically(source: &Path, destination: &Path, run_temp_root: &Path) -> Result<()> {
    fs::create_dir_all(
        destination
            .parent()
            .ok_or_else(|| anyhow!("destination has no parent"))?,
    )?;
    fs::create_dir_all(run_temp_root)?;
    let temporary = temporary_path(run_temp_root, destination);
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

fn copy_directory_files(source: &Path, destination: &Path, run_temp_root: &Path) -> Result<()> {
    if !source.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            copy_file_atomically(
                &entry.path(),
                &destination.join(entry.file_name()),
                run_temp_root,
            )?;
        }
    }
    Ok(())
}

fn copy_matching_files(
    source: &Path,
    destination: &Path,
    run_temp_root: &Path,
    predicate: impl Fn(&str) -> bool,
) -> Result<()> {
    if !source.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.file_type()?.is_file() && predicate(&name) {
            copy_file_atomically(&entry.path(), &destination.join(&name), run_temp_root)?;
        }
    }
    Ok(())
}

pub fn install_atomic(
    temp: &Path,
    dest: &Path,
    run_temp_root: &Path,
    changed: &HashSet<Component>,
) -> Result<()> {
    let source_runtime = temp.join("runtime");
    let destination_runtime = dest.join("runtime");
    fs::create_dir_all(&destination_runtime)?;

    let manifest = source_runtime.join("manifest.json");
    if manifest.is_file() {
        copy_file_atomically(
            &manifest,
            &destination_runtime.join("manifest.json"),
            run_temp_root,
        )?;
    }

    if changed.contains(&Component::Node) {
        copy_directory_files(
            &source_runtime.join("node"),
            &destination_runtime.join("node"),
            run_temp_root,
        )?;
    }

    if changed.contains(&Component::Ffmpeg) || changed.contains(&Component::Ffprobe) {
        let source_ffmpeg = source_runtime.join("ffmpeg");
        let destination_ffmpeg = destination_runtime.join("ffmpeg");
        copy_matching_files(&source_ffmpeg, &destination_ffmpeg, run_temp_root, |name| {
            matches!(
                name,
                "LICENSE.txt" | "SOURCE.md" | "THIRD_PARTY_NOTICES.txt"
            )
        })?;
        if changed.contains(&Component::Ffmpeg) {
            copy_matching_files(&source_ffmpeg, &destination_ffmpeg, run_temp_root, |name| {
                name.starts_with("ffmpeg")
            })?;
        }
        if changed.contains(&Component::Ffprobe) {
            copy_matching_files(&source_ffmpeg, &destination_ffmpeg, run_temp_root, |name| {
                name.starts_with("ffprobe")
            })?;
        }
    }
    Ok(())
}
