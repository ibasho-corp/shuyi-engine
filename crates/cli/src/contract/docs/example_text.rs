//! What `docs` reads of an example's Rust file (ADR-0154): its `//!` lines
//! and its public names. One file for two crates: the corpus reads it, and
//! `build.rs` includes it by `#[path]` to embed only this text of each
//! example's `.rs` file, not the file. So it uses nothing
//! but `std`.

/// What an example's Rust file says of itself: its `//!` lines, then the
/// names after `pub fn`, `pub struct`, `pub enum` and `impl`.
pub fn example_text(source: &str) -> String {
    let mut doc = Vec::new();
    let mut names = Vec::new();
    for line in source.lines() {
        let bare = line.trim_start();
        if let Some(said) = bare.strip_prefix("//!") {
            doc.push(said.strip_prefix(' ').unwrap_or(said));
            continue;
        }
        for item in ["pub fn ", "pub struct ", "pub enum "] {
            if let Some(rest) = bare.strip_prefix(item) {
                let end = rest
                    .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len());
                if end > 0 {
                    names.push(rest[..end].to_owned());
                }
            }
        }
        if let Some(rest) = bare.strip_prefix("impl")
            && rest.starts_with([' ', '<'])
        {
            let end = rest.find(['{', ';']).unwrap_or(rest.len());
            let rest = rest[..end].split(" where").next().unwrap_or("");
            let signature = rest.trim();
            if !signature.is_empty() {
                let gap = if signature.starts_with('<') { "" } else { " " };
                names.push(format!("impl{gap}{signature}"));
            }
        }
    }
    let mut text = doc.join("\n").trim().to_owned();
    if !names.is_empty() {
        text.push_str("\n\n");
        text.push_str(&names.join("\n"));
    }
    text.trim().to_owned()
}
