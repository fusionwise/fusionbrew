use std::path::Path;

#[test]
fn separates_distinct_artifacts_with_the_same_version() {
    let raw = include_str!("../../../examples/formula/ripgrep.toml");
    let item = fbrew_manifest::parse(raw).unwrap();
    let other = fbrew_manifest::parse(&raw.replace("0000", "aaaa")).unwrap();
    let a = fbrew_store::artifact_path(Path::new("store"), &item);
    assert!(a.starts_with("store/ripgrep/14.1.1"));
    assert_ne!(a, fbrew_store::artifact_path(Path::new("store"), &other));
}
