use std::collections::HashSet;
use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::core::layout::RuntimePaths;
use crate::core::state::Component;
use crate::infra::install::{extract_runtime, install_atomic};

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
    assert!(
        root.join(format!("{}/ffmpeg.exe", RuntimePaths::FFMPEG))
            .is_file()
    );
    assert!(
        !root
            .join(format!("{}/node.exe", RuntimePaths::NODE))
            .exists()
    );
    assert!(
        !root
            .join(format!("{}/ffprobe.exe", RuntimePaths::FFMPEG))
            .exists()
    );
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
    let run_temp = root.join("run");
    fs::create_dir_all(&run_temp).unwrap();
    install_atomic(&temp, &root, &run_temp, &changed).unwrap();
    assert_eq!(fs::read_dir(&run_temp).unwrap().count(), 0);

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
