#[derive(serde::Deserialize)]
pub struct Formula {
    name: String,
    version: String,
    sha256: String,
    schema_version: u32,
}

impl Formula {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

pub fn parse(raw: &str) -> Result<Formula, String> {
    let item: Formula = toml::from_str(raw).map_err(|e: toml::de::Error| e.to_string())?;
    let valid_name = item.name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && item
            .name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".+-".contains(&b));
    let valid_version = item.version.split('.').count() == 3
        && item
            .version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    if item.schema_version != 1
        || !valid_name
        || !valid_version
        || item.sha256.len() != 64
        || !item
            .sha256
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("invalid v1 Formula metadata".into());
    }
    Ok(item)
}
