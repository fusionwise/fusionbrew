use std::process::Command;
#[test]
fn resolves_fixture_and_rejects_missing_package() {
    let run = |name: &str| {
        Command::new(env!("CARGO_BIN_EXE_fbrew"))
            .args(["../../examples", name])
            .output()
            .unwrap()
    };
    assert_eq!(run("ripgrep").stdout, b"ripgrep 14.1.1\n");
    assert!(!run("missing").status.success());
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_fbrew"))
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn rejects_modified_manifest() {
    let tmp = std::env::temp_dir().join(format!("fbrew-tamper-{}", std::process::id()));
    std::fs::create_dir(&tmp).unwrap();
    std::fs::create_dir(tmp.join("formula")).unwrap();
    std::fs::copy("../../examples/tap-index.json", tmp.join("tap-index.json")).unwrap();
    std::fs::write(tmp.join("formula/ripgrep.toml"), "modified").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_fbrew"))
        .arg(&tmp)
        .arg("ripgrep")
        .output()
        .unwrap();
    std::fs::remove_dir_all(tmp).unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("digest mismatch"));
}
