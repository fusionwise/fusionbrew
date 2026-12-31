#![cfg(unix)]

use flate2::{Compression, write::GzEncoder};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::{Command, Output};
use tar::{Builder, EntryType, Header};

type Member<'a> = (&'a str, u32, EntryType, &'a [u8]);

fn fixture(tap: &Path, archive: &Path, version: &str, members: &[Member<'_>]) {
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for &(name, mode, kind, contents) in members {
        let mut header = Header::new_ustar();
        header.set_mode(mode);
        header.set_size(contents.len() as u64);
        header.set_entry_type(kind);
        tar.append_data(&mut header, name, contents).unwrap();
    }
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    let archive_digest = Sha256::digest(&bytes);
    fs::write(archive, bytes).unwrap();
    let manifest = format!(
        "schema_version = 1\nname = 'ripgrep'\nversion = '{version}'\nsha256 = '{archive_digest:x}'\n"
    );
    let formula = tap.join("formula");
    fs::create_dir_all(&formula).unwrap();
    fs::write(formula.join("ripgrep.toml"), &manifest).unwrap();
    let index = serde_json::json!({
        "schema_version": 1,
        "tap_name": "core",
        "revision": "fixture",
        "entries": [{
            "rel_path": "formula/ripgrep.toml",
            "sha256": format!("{:x}", Sha256::digest(manifest.as_bytes())),
        }],
    });
    fs::write(tap.join("tap-index.json"), index.to_string()).unwrap();
}

fn format_archive(tap: &Path, archive: &Path, version: &str, output: &[u8]) {
    let mut script = b"#!/bin/sh\nprintf '".to_vec();
    script.extend_from_slice(output);
    script.extend_from_slice(b"'\n");
    fixture(
        tap,
        archive,
        version,
        &[
            ("bin/rg", 0o755, EntryType::Regular, &script),
            ("LICENSE-MIT", 0o644, EntryType::Regular, b"test license"),
            (
                "licenses/dependency.txt",
                0o644,
                EntryType::Regular,
                b"test notice",
            ),
        ],
    );
}

fn install(tap: &Path, archive: &Path, prefix: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fbrew"))
        .arg("install")
        .arg(tap)
        .args(["ripgrep", "--archive"])
        .arg(archive)
        .arg("--prefix")
        .arg(prefix)
        .output()
        .unwrap()
}

fn assert_success(result: Output) {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn assert_active(prefix: &Path, expected: &[u8]) {
    let result = Command::new(prefix.join("current/ripgrep/bin/rg"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, expected);
    assert!(prefix.read_dir().unwrap().all(|entry| {
        let name = entry.unwrap().file_name();
        name == "store" || name == "current"
    }));
}

fn private_directory(path: &Path) {
    fs::create_dir_all(path).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
}

fn write_catalog(tap: &Path, version: &str, bytes: &[u8]) {
    let manifest = format!(
        "schema_version = 1\nname = 'ripgrep'\nversion = '{version}'\nsha256 = '{:x}'\n",
        Sha256::digest(bytes)
    );
    let formula = tap.join("formula");
    fs::create_dir_all(&formula).unwrap();
    fs::write(formula.join("ripgrep.toml"), &manifest).unwrap();
    let index = serde_json::json!({
        "schema_version": 1,
        "tap_name": "core",
        "revision": "fixture",
        "entries": [{
            "rel_path": "formula/ripgrep.toml",
            "sha256": format!("{:x}", Sha256::digest(manifest.as_bytes())),
        }],
    });
    fs::write(tap.join("tap-index.json"), index.to_string()).unwrap();
}

#[test]
fn installs_archive_and_activates_one_package_pointer() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    assert_success(install(&tap, &archive, &prefix));
    assert_active(&prefix, b"first\n");
    let current = fs::read_link(prefix.join("current/ripgrep")).unwrap();
    assert!(current.starts_with(prefix.join("store/ripgrep/14.1.1")));
}

#[test]
fn upgrades_only_after_new_archive_is_verified() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let first = tmp.path().join("first.tar.gz");
    let second = tmp.path().join("second.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &first, "14.1.1", b"first\n");
    assert_success(install(&tap, &first, &prefix));
    format_archive(&tap, &second, "14.1.2", b"second\n");
    assert_success(install(&tap, &second, &prefix));
    assert_active(&prefix, b"second\n");
    let current = fs::read_link(prefix.join("current/ripgrep")).unwrap();
    assert!(current.starts_with(prefix.join("store/ripgrep/14.1.2")));
    assert!(prefix.join("store/ripgrep/14.1.1").exists());
}

#[test]
fn rejects_existing_digest_directory_with_modified_content() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    assert_success(install(&tap, &archive, &prefix));
    let stored = fs::read_link(prefix.join("current/ripgrep")).unwrap();
    fs::write(stored.join("bin/rg"), b"tampered").unwrap();
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("differs from verified archive"));
    assert_eq!(fs::read(stored.join("bin/rg")).unwrap(), b"tampered");
}

#[test]
fn rejects_unsafe_archive_during_upgrade_without_replacing_command() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let good = tmp.path().join("good.tar.gz");
    let bad = tmp.path().join("bad.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &good, "14.1.1", b"first\n");
    assert_success(install(&tap, &good, &prefix));
    fixture(
        &tap,
        &bad,
        "14.1.2",
        &[
            ("bin/rg", 0o755, EntryType::Regular, b"#!/bin/sh\nexit 0\n"),
            ("bin/escape", 0o777, EntryType::Symlink, b"/tmp/escape"),
        ],
    );
    let result = install(&tap, &bad, &prefix);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("unsafe archive"));
    assert_active(&prefix, b"first\n");
    assert!(!prefix.join("store/ripgrep/14.1.2").exists());
}

#[test]
fn rejected_upgrade_preserves_active_version() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let good = tmp.path().join("good.tar.gz");
    let bad = tmp.path().join("bad.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &good, "14.1.1", b"first\n");
    assert_success(install(&tap, &good, &prefix));
    fixture(
        &tap,
        &bad,
        "14.1.2",
        &[("bin/rg", 0o755, EntryType::Regular, b"second\n")],
    );
    fs::write(&bad, b"corrupt").unwrap();
    let result = install(&tap, &bad, &prefix);
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr).contains("archive digest mismatch"),
        "{result:?}"
    );
    assert_active(&prefix, b"first\n");
}

#[test]
fn reinstalling_same_verified_archive_keeps_one_active_package() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    assert_success(install(&tap, &archive, &prefix));
    assert_success(install(&tap, &archive, &prefix));
    assert_active(&prefix, b"first\n");
    assert_eq!(fs::read_dir(prefix.join("current")).unwrap().count(), 1);
}

#[test]
fn rejects_raw_parent_traversal_header() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    let mut header = Header::new_ustar();
    header.set_size(1);
    header.set_mode(0o644);
    header.set_entry_type(EntryType::Regular);
    let path = b"../escape";
    header.as_mut_bytes()[..path.len()].copy_from_slice(path);
    header.set_cksum();
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    tar.get_mut().write_all(header.as_bytes()).unwrap();
    tar.get_mut().write_all(b"x").unwrap();
    tar.get_mut().write_all(&[0; 511]).unwrap();
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    fs::write(&archive, &bytes).unwrap();
    let formula = tap.join("formula");
    fs::create_dir_all(&formula).unwrap();
    let manifest = format!(
        "schema_version = 1\nname = 'ripgrep'\nversion = '14.1.1'\nsha256 = '{:x}'\n",
        Sha256::digest(&bytes)
    );
    fs::write(formula.join("ripgrep.toml"), &manifest).unwrap();
    let index = serde_json::json!({
        "schema_version": 1,
        "tap_name": "core",
        "revision": "fixture",
        "entries": [{
            "rel_path": "formula/ripgrep.toml",
            "sha256": format!("{:x}", Sha256::digest(manifest.as_bytes())),
        }],
    });
    fs::write(tap.join("tap-index.json"), index.to_string()).unwrap();
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("unsafe archive"));
    assert!(!prefix.exists());
}

#[test]
fn rejects_truncated_archive_with_matching_declared_digest() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let mut header = Header::new_ustar();
    header.set_mode(0o755);
    header.set_size(4096);
    header.set_entry_type(EntryType::Regular);
    tar.get_mut()
        .write_all({
            header.set_path("bin/rg").unwrap();
            header.set_cksum();
            header.as_bytes()
        })
        .unwrap();
    tar.get_mut().write_all(&[0; 512]).unwrap();
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    fs::write(&archive, &bytes).unwrap();
    let formula = tap.join("formula");
    fs::create_dir_all(&formula).unwrap();
    let manifest = format!(
        "schema_version = 1\nname = 'ripgrep'\nversion = '14.1.1'\nsha256 = '{:x}'\n",
        Sha256::digest(&bytes)
    );
    fs::write(formula.join("ripgrep.toml"), &manifest).unwrap();
    let index = serde_json::json!({
        "schema_version": 1,
        "tap_name": "core",
        "revision": "fixture",
        "entries": [{
            "rel_path": "formula/ripgrep.toml",
            "sha256": format!("{:x}", Sha256::digest(manifest.as_bytes())),
        }],
    });
    fs::write(tap.join("tap-index.json"), index.to_string()).unwrap();
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success());
    assert!(!prefix.exists());
}

#[test]
fn failed_pointer_replacement_preserves_previous_active_command() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let first = tmp.path().join("first.tar.gz");
    let second = tmp.path().join("second.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &first, "14.1.1", b"first\n");
    assert_success(install(&tap, &first, &prefix));
    let original = fs::read_link(prefix.join("current/ripgrep")).unwrap();
    fs::remove_file(prefix.join("current/ripgrep")).unwrap();
    fs::create_dir(prefix.join("current/ripgrep")).unwrap();
    format_archive(&tap, &second, "14.1.2", b"second\n");
    let result = install(&tap, &second, &prefix);
    assert!(!result.status.success());
    assert!(prefix.join("current/ripgrep").is_dir());
    fs::remove_dir(prefix.join("current/ripgrep")).unwrap();
    std::os::unix::fs::symlink(original, prefix.join("current/ripgrep")).unwrap();
    assert_active(&prefix, b"first\n");
}

#[test]
fn rejects_duplicate_and_unsafe_members() {
    let cases: Vec<Vec<Member<'_>>> = vec![
        vec![
            ("bin/rg", 0o755, EntryType::Regular, b"first"),
            ("bin/rg", 0o755, EntryType::Regular, b"second"),
        ],
        vec![("bin", 0o755, EntryType::Regular, b"not a directory")],
        vec![("bin/rg", 0o644, EntryType::Regular, b"not executable")],
        vec![("bin/rg", 0o4755, EntryType::Regular, b"setuid")],
        vec![("unexpected", 0o644, EntryType::Regular, b"bad")],
    ];
    for members in cases {
        let tmp = tempfile::tempdir().unwrap();
        let tap = tmp.path().join("tap");
        let archive = tmp.path().join("rg.tar.gz");
        let prefix = tmp.path().join("prefix");
        fixture(&tap, &archive, "14.1.1", &members);
        let result = install(&tap, &archive, &prefix);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("unsafe archive"));
        assert!(!prefix.exists());
    }
}

#[test]
fn rejects_insecure_existing_prefix() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    fs::create_dir(&prefix).unwrap();
    fs::set_permissions(&prefix, fs::Permissions::from_mode(0o755)).unwrap();
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("private real directory"));
    assert!(!prefix.join("store").exists());
}

#[test]
fn rejects_unsafe_archive_without_creating_prefix() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    fixture(
        &tap,
        &archive,
        "14.1.1",
        &[("bin/escape", 0o777, EntryType::Symlink, b"/tmp/escape")],
    );
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("unsafe archive"));
    assert!(!prefix.exists());
}

#[test]
fn rejects_pax_size_above_member_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    let size = 128 * 1024 * 1024 + 1_u64;
    let payload = format!("size={size}\n");
    let mut length = payload.len() + 2;
    loop {
        let needed = payload.len() + 1 + length.to_string().len();
        if needed == length {
            break;
        }
        length = needed;
    }
    let record = format!("{length} {payload}");
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let mut pax = Header::new_ustar();
    pax.set_mode(0o644);
    pax.set_size(record.len() as u64);
    pax.set_entry_type(EntryType::XHeader);
    tar.append_data(&mut pax, "pax-header", record.as_bytes())
        .unwrap();
    let mut binary = Header::new_ustar();
    binary.set_mode(0o755);
    binary.set_size(1);
    binary.set_entry_type(EntryType::Regular);
    binary.set_path("bin/rg").unwrap();
    binary.set_cksum();
    tar.get_mut().write_all(binary.as_bytes()).unwrap();
    let zeros = [0_u8; 8192];
    let mut remaining = size;
    while remaining > 0 {
        let count = remaining.min(zeros.len() as u64) as usize;
        tar.get_mut().write_all(&zeros[..count]).unwrap();
        remaining -= count as u64;
    }
    tar.get_mut()
        .write_all(&zeros[..(512 - size as usize % 512) % 512])
        .unwrap();
    let mut license = Header::new_ustar();
    license.set_mode(0o644);
    license.set_size(12);
    license.set_entry_type(EntryType::Regular);
    tar.append_data(&mut license, "LICENSE-MIT", &b"test license"[..])
        .unwrap();
    let bytes = tar.into_inner().unwrap().finish().unwrap();
    fs::write(&archive, &bytes).unwrap();
    write_catalog(&tap, "14.1.1", &bytes);
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stderr).contains("unsafe archive"));
    assert!(!prefix.exists());
}

fn assert_parent_symlink_rejected(component: &str) {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let prefix = tmp.path().join("prefix");
    let outside = tmp.path().join("outside");
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    private_directory(&prefix);
    private_directory(&outside);
    match component {
        "store" | "current" => symlink(&outside, prefix.join(component)).unwrap(),
        "version" => {
            private_directory(&prefix.join("store"));
            private_directory(&prefix.join("store/ripgrep"));
            symlink(&outside, prefix.join("store/ripgrep/14.1.1")).unwrap();
        }
        _ => panic!("unknown component"),
    }
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success(), "{component}: {result:?}");
    assert!(String::from_utf8_lossy(&result.stderr).contains("private real directory"));
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}

#[test]
fn rejects_store_parent_symlink() {
    assert_parent_symlink_rejected("store");
}

#[test]
fn rejects_current_parent_symlink() {
    assert_parent_symlink_rejected("current");
}

#[test]
fn rejects_version_parent_symlink() {
    assert_parent_symlink_rejected("version");
}

#[test]
fn rejects_populated_version_parent_symlink() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    let donor = tmp.path().join("donor");
    let prefix = tmp.path().join("prefix");
    let outside = tmp.path().join("outside");
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    assert_success(install(&tap, &archive, &donor));
    let donor_target = fs::read_link(donor.join("current/ripgrep")).unwrap();
    private_directory(&prefix);
    private_directory(&prefix.join("store"));
    private_directory(&prefix.join("store/ripgrep"));
    private_directory(&outside);
    fs::rename(
        &donor_target,
        outside.join(donor_target.file_name().unwrap()),
    )
    .unwrap();
    symlink(&outside, prefix.join("store/ripgrep/14.1.1")).unwrap();
    let result = install(&tap, &archive, &prefix);
    assert!(!result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stderr).contains("private real directory"));
    assert!(fs::symlink_metadata(prefix.join("current/ripgrep")).is_err());
}

#[test]
fn relative_prefix_activates_a_usable_command() {
    let tmp = tempfile::tempdir().unwrap();
    let tap = tmp.path().join("tap");
    let archive = tmp.path().join("rg.tar.gz");
    private_directory(&tmp.path().join("relative"));
    format_archive(&tap, &archive, "14.1.1", b"first\n");
    let result = Command::new(env!("CARGO_BIN_EXE_fbrew"))
        .current_dir(tmp.path())
        .arg("install")
        .arg(&tap)
        .args(["ripgrep", "--archive"])
        .arg(&archive)
        .args(["--prefix", "relative/prefix"])
        .output()
        .unwrap();
    assert_success(result);
    assert_active(&tmp.path().join("relative/prefix"), b"first\n");
}
