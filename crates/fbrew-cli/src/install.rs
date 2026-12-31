use fbrew_manifest::Formula;
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::io::{self, Read};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, symlink};
use std::path::{Component, Path, PathBuf};
use tar::Archive;
use tempfile::TempDir;

const MAX_MEMBER_BYTES: u64 = 128 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn private_directory(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.is_dir()
                || metadata.file_type().is_symlink()
                || metadata.mode() & 0o077 != 0
            {
                eprintln!("Unsafe private prefix directory: {}", path.display());
                return Err(invalid(
                    "trusted private prefix must be a private real directory",
                ));
            }
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::DirBuilder::new().mode(0o700).create(path)
        }
        Err(error) => Err(error),
    }
}

fn safe_path(entry: &tar::Entry<'_, GzDecoder<fs::File>>) -> io::Result<PathBuf> {
    let path = entry.path()?.into_owned();
    if !path
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(invalid("unsafe archive member path"));
    }
    Ok(path)
}

fn allowed_file(path: &Path) -> bool {
    let mut parts = path.iter();
    match parts.next().and_then(|part| part.to_str()) {
        Some("bin") => parts.count() == 1,
        Some("licenses") => parts.next().is_some(),
        _ => matches!(path.to_str(), Some("LICENSE-MIT" | "UNLICENSE" | "LICENSE")),
    }
}

fn write_members(reader: fs::File, staging: &Path) -> io::Result<()> {
    let mut archive = Archive::new(GzDecoder::new(reader));
    let mut paths = HashSet::new();
    let mut directories = HashSet::from([
        PathBuf::new(),
        PathBuf::from("bin"),
        PathBuf::from("licenses"),
    ]);
    let mut total = 0_u64;
    let mut executable = false;
    let mut license = false;
    for member in archive.entries()? {
        let member = member?;
        let path = safe_path(&member)?;
        let kind = member.header().entry_type();
        let size = member.size();
        if (!kind.is_file() && !kind.is_dir())
            || size > MAX_MEMBER_BYTES
            || !paths.insert(path.clone())
        {
            return Err(invalid(
                "unsafe archive member type, size or duplicate path",
            ));
        }
        if kind.is_dir() {
            if !allowed_file(path.join("placeholder").as_path())
                && path != Path::new("bin")
                && path != Path::new("licenses")
            {
                return Err(invalid("unsafe archive directory"));
            }
            directories.insert(path);
            continue;
        }
        if !allowed_file(&path) {
            return Err(invalid("unsafe archive layout"));
        }
        if path
            .parent()
            .is_none_or(|parent| !directories.contains(parent) && !parent.as_os_str().is_empty())
        {
            return Err(invalid("unsafe archive parent directory"));
        }
        let mode = member.header().mode()?;
        if mode & 0o7000 != 0 || (path.starts_with("bin") && mode & 0o111 == 0) {
            return Err(invalid("unsafe archive permissions"));
        }
        total = total
            .checked_add(size)
            .ok_or_else(|| invalid("archive size overflow"))?;
        if total > MAX_TOTAL_BYTES {
            return Err(invalid("unsafe archive total size"));
        }
        let target = staging.join(&path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode & 0o777)
            .open(target)?;
        let copied = io::copy(&mut member.take(size), &mut file).map_err(|error| {
            eprintln!("Failed extracting {}: {error}", path.display());
            error
        })?;
        if copied != size {
            return Err(invalid("truncated archive member"));
        }
        file.sync_all()?;
        executable |= path.starts_with("bin");
        license |= matches!(path.to_str(), Some("LICENSE-MIT" | "UNLICENSE" | "LICENSE"))
            || path.starts_with("licenses");
    }
    if !executable || !license {
        return Err(invalid("unsafe archive requires an executable and license"));
    }
    Ok(())
}

fn matching_directory(path: &Path, staging: &Path) -> io::Result<bool> {
    fn visit(left: &Path, right: &Path) -> io::Result<bool> {
        let mut left_names = fs::read_dir(left)?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        let mut right_names = fs::read_dir(right)?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<io::Result<Vec<_>>>()?;
        left_names.sort();
        right_names.sort();
        if left_names != right_names {
            return Ok(false);
        }
        for name in left_names {
            let left = left.join(&name);
            let right = right.join(&name);
            let left_meta = fs::symlink_metadata(&left)?;
            let right_meta = fs::symlink_metadata(&right)?;
            if left_meta.file_type() != right_meta.file_type()
                || left_meta.mode() != right_meta.mode()
            {
                return Ok(false);
            }
            if left_meta.is_dir() {
                if !visit(&left, &right)? {
                    return Ok(false);
                }
            } else if left_meta.is_file() {
                if Sha256::digest(fs::read(left)?) != Sha256::digest(fs::read(right)?) {
                    return Ok(false);
                }
            } else {
                return Ok(false);
            }
        }
        Ok(true)
    }
    if fs::symlink_metadata(path)?.file_type().is_symlink() {
        return Ok(false);
    }
    visit(path, staging)
}

fn activate(prefix: &Path, item: &Formula, target: &Path) -> io::Result<()> {
    let current = prefix.join("current");
    private_directory(&current)?;
    let link = current.join(item.name());
    let temporary = TempDir::new_in(&current)?;
    let replacement = temporary.path().join("next");
    symlink(target, &replacement)?;
    fs::rename(&replacement, &link)?;
    let directory = fs::File::open(&current)?;
    directory.sync_all()?;
    fs::remove_dir(temporary.path())
}

pub fn install_archive(item: &Formula, archive: &Path, prefix: &Path) -> io::Result<()> {
    let (prefix, new_prefix) = match fs::symlink_metadata(prefix) {
        Ok(_) => {
            private_directory(prefix)?;
            if prefix.is_absolute() {
                (prefix.to_path_buf(), false)
            } else {
                (prefix.canonicalize()?, false)
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if prefix.is_absolute() {
                (prefix.to_path_buf(), true)
            } else {
                let parent = prefix
                    .parent()
                    .filter(|path| !path.as_os_str().is_empty())
                    .unwrap_or(Path::new("."))
                    .canonicalize()?;
                let name = prefix
                    .file_name()
                    .ok_or_else(|| invalid("trusted private prefix needs a directory name"))?;
                (parent.join(name), true)
            }
        }
        Err(error) => return Err(error),
    };
    let digest = Sha256::digest(fs::read(archive)?);
    if format!("{digest:x}") != item.sha256() {
        return Err(invalid("archive digest mismatch"));
    }
    if new_prefix {
        private_directory(&prefix)?;
    }
    let result = (|| {
        let store = prefix.join("store");
        private_directory(&store)?;
        let staging = TempDir::new_in(&store)?;
        write_members(fs::File::open(archive)?, staging.path())?;
        let target = fbrew_store::artifact_path(&store, item);
        let package = store.join(item.name());
        private_directory(&package)?;
        let version = package.join(item.version());
        private_directory(&version)?;
        if target.exists() {
            if !matching_directory(&target, staging.path())? {
                return Err(invalid(
                    "existing digest directory differs from verified archive",
                ));
            }
        } else {
            fs::rename(staging.path(), &target)?;
            let _ = staging.keep();
        }
        activate(&prefix, item, &target)?;
        eprintln!(
            "Installed {} {} at {}",
            item.name(),
            item.version(),
            target.display()
        );
        Ok(())
    })();
    if new_prefix
        && result.is_err()
        && let Err(error) = fs::remove_dir_all(&prefix)
    {
        eprintln!(
            "Unable to clean failed private prefix {}: {error}",
            prefix.display()
        );
    }
    result
}
