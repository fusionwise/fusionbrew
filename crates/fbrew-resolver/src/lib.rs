use fbrew_manifest::Formula;

pub fn select<'a>(items: &'a [Formula], name: &str) -> Result<&'a Formula, &'static str> {
    let mut seen = std::collections::HashSet::new();
    if items.iter().any(|item| !seen.insert(item.name())) {
        return Err("duplicate package name");
    }
    items
        .iter()
        .find(|item| item.name() == name)
        .ok_or("package not found")
}
