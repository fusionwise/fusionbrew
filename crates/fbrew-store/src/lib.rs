use fbrew_manifest::Formula;
use std::path::{Path, PathBuf};

pub fn artifact_path(root: &Path, item: &Formula) -> PathBuf {
    root.join(item.name())
        .join(item.version())
        .join(item.sha256())
}
