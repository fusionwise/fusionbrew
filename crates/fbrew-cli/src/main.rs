#[cfg(unix)]
mod install;

use sha2::{Digest, Sha256};
use std::path::{Component, Path};

#[derive(serde::Deserialize)]
struct Catalog {
    schema_version: u32,
    tap_name: String,
    revision: String,
    entries: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    rel_path: String,
    sha256: String,
}

use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let (dir, name, archive, prefix) = match args.as_slice() {
        [_, dir, name] => (dir.as_str(), name.as_str(), None, None),
        #[cfg(unix)]
        [
            _,
            command,
            dir,
            name,
            archive_flag,
            archive,
            prefix_flag,
            prefix,
        ] if command == "install" && archive_flag == "--archive" && prefix_flag == "--prefix" => {
            (dir.as_str(), name.as_str(), Some(archive), Some(prefix))
        }
        _ => {
            return Err("usage: fbrew <catalog-directory> <name> | fbrew install <catalog-directory> <name> --archive <tar.gz> --prefix <new-private-prefix>".into());
        }
    };
    let root = Path::new(dir).canonicalize()?;
    let index: Catalog = serde_json::from_slice(&fs::read(root.join("tap-index.json"))?)?;
    if index.schema_version != 1 || index.tap_name != "core" || index.revision.trim().is_empty() {
        return Err("expected a v1 core index".into());
    }
    let mut items = Vec::new();
    for entry in index.entries {
        let rel = Path::new(&entry.rel_path);
        if !rel.starts_with("formula")
            || !rel
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
            || !rel.extension().is_some_and(|e| e == "toml")
        {
            return Err("invalid manifest path".into());
        }
        let path = root.join(rel).canonicalize()?;
        if !path.starts_with(root.join("formula")) || !path.is_file() {
            return Err("manifest outside catalog".into());
        }
        let bytes = fs::read(path)?;
        if format!("{:x}", Sha256::digest(&bytes)) != entry.sha256 {
            return Err("manifest digest mismatch".into());
        }
        items.push(fbrew_manifest::parse(std::str::from_utf8(&bytes)?)?);
    }
    eprintln!("Validated {} formulas", items.len());
    let item = fbrew_resolver::select(&items, name)?;
    #[cfg(unix)]
    if let (Some(archive), Some(prefix)) = (archive, prefix) {
        install::install_archive(item, Path::new(archive), Path::new(prefix))?;
        println!("{} {}", item.name(), item.version());
        return Ok(());
    }
    #[cfg(not(unix))]
    let _ = (archive, prefix);
    eprintln!(
        "Proposed store path: {}",
        fbrew_store::artifact_path(std::path::Path::new("store"), item).display()
    );
    println!("{} {}", item.name(), item.version());
    Ok(())
}
