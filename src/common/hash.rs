use sha2::{Digest, Sha256};

pub fn normalize(s: &str) -> String {
    let lower = s.to_lowercase();
    lower.trim().chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect::<String>()
        .split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn content_hash(vi: &str, en: &str) -> String {
    let base = format!("{}||{}", normalize(vi), normalize(en));
    let mut hasher = Sha256::new();
    hasher.update(base.as_bytes());
    hex::encode(hasher.finalize())
}
