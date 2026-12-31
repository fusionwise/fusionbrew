#[test]
fn rejects_duplicate_names() {
    let raw = include_str!("../../../examples/formula/ripgrep.toml");
    let items = [
        fbrew_manifest::parse(&raw.replace("ripgrep", "fd")).unwrap(),
        fbrew_manifest::parse(raw).unwrap(),
        fbrew_manifest::parse(raw).unwrap(),
    ];
    assert!(fbrew_resolver::select(&items, "fd").is_err());
    assert!(fbrew_resolver::select(&items, "ripgrep").is_err());
}
