use crate::work::{tracked, within};
use anyhow::{Result, ensure};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Serialize)]
pub struct FileSize {
    path: PathBuf,
    bytes: u64,
}

#[derive(Serialize)]
pub struct Duplicate {
    files: Vec<PathBuf>,
    potential_bytes: u64,
}

#[derive(Serialize)]
pub struct Summary {
    target: PathBuf,
    pub bytes: u64,
    files: usize,
    by_extension: BTreeMap<String, u64>,
    largest: Vec<FileSize>,
    duplicates: Vec<Duplicate>,
}

pub fn summarize(
    root: &Path,
    target: &Path,
    git_only: bool,
    find_duplicates: bool,
) -> Result<Summary> {
    ensure!(
        !root.join(target).is_symlink(),
        "size target is a symlink: {}",
        target.display()
    );
    let start = within(root, target)?;
    let paths = if git_only {
        tracked(root)?.into_iter().map(|p| root.join(p)).collect()
    } else {
        WalkDir::new(&start)
            .into_iter()
            .filter_entry(|entry| entry.file_name() != ".git")
            .filter_map(|entry| match entry {
                Ok(entry) if entry.file_type().is_file() => Some(Ok(entry.into_path())),
                Ok(_) => None,
                Err(error) => Some(Err(error)),
            })
            .collect::<std::result::Result<Vec<_>, _>>()?
    };

    let mut sizes = Vec::new();
    let mut groups = BTreeMap::new();
    let mut buckets: BTreeMap<u64, Vec<PathBuf>> = BTreeMap::new();
    for path in paths {
        if !path.starts_with(&start) {
            continue;
        }
        let rel = path.strip_prefix(root)?;
        if rel.components().any(|part| part.as_os_str() == ".git") {
            continue;
        }
        if git_only
            && path
                .ancestors()
                .take_while(|item| *item != root)
                .any(Path::is_symlink)
        {
            continue;
        }
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => meta,
            Ok(_) => continue,
            Err(error) if error.kind() == io::ErrorKind::NotFound && git_only => continue,
            Err(error) => return Err(error.into()),
        };
        let bytes = meta.len();
        let extension = path.extension().map_or_else(
            || "(no extension)".to_owned(),
            |value| value.to_string_lossy().to_ascii_lowercase(),
        );
        *groups.entry(extension).or_insert(0) += bytes;
        if find_duplicates && bytes != 0 {
            buckets.entry(bytes).or_default().push(rel.to_owned());
        }
        sizes.push(FileSize {
            path: rel.to_owned(),
            bytes,
        });
    }
    let bytes = sizes.iter().map(|file| file.bytes).sum();
    let files = sizes.len();
    sizes.sort_unstable_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    sizes.truncate(15);
    let mut duplicates = Vec::new();
    for (bytes, bucket) in buckets.into_iter().filter(|(_, bucket)| bucket.len() > 1) {
        let mut matches = BTreeMap::<[u8; 32], Vec<PathBuf>>::new();
        for path in bucket {
            let mut hash = Sha256::new();
            io::copy(&mut File::open(root.join(&path))?, &mut hash)?;
            matches
                .entry(hash.finalize().into())
                .or_default()
                .push(path);
        }
        for mut files in matches.into_values().filter(|files| files.len() > 1) {
            files.sort_unstable();
            duplicates.push(Duplicate {
                potential_bytes: bytes * (files.len() as u64 - 1),
                files,
            });
        }
    }
    duplicates.sort_unstable_by(|a, b| {
        b.potential_bytes
            .cmp(&a.potential_bytes)
            .then_with(|| a.files.cmp(&b.files))
    });
    Ok(Summary {
        target: target.into(),
        bytes,
        files,
        by_extension: groups,
        largest: sizes,
        duplicates,
    })
}
