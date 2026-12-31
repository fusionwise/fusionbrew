#[test]
fn rejects_corrupt_archive_metadata() {
    let raw = include_str!("../../../examples/formula/ripgrep.toml");
    assert_eq!(fbrew_manifest::parse(raw).unwrap().name(), "ripgrep");
    for bad in [
        raw.replace("0000", "xxxx"),
        raw.replace("14.1.1", "1.x"),
        raw.replace("ripgrep", "../bad"),
        raw.replace("= 1", "= 2"),
    ] {
        assert!(fbrew_manifest::parse(&bad).is_err());
    }
}
