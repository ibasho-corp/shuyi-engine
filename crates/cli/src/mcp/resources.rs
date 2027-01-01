//! What the MCP server serves to read whole (ADR-0154 §6), as it embeds it
//! at the engine's revision it was built from: the skill pack, the Learn
//! pages, the direction guides and the contract's schemas.
//!
//! | URI | Is | Listed by |
//! | --- | -- | --------- |
//! | `skill://<name>/<path>` | a file of the skill `name`, its bytes as they are | `skills/list` (2026-07-28), and `resources/list` its `SKILL.md` on the old protocol |
//! | `shuyi://learn/<path>` | the Learn page at `site/content/learn/<path>`: `# <title>`, then its text as its Markdown twin reads it | `resources/list` |
//! | `shuyi://guides/<file>` | the direction guide `<file>` of `docs/guides`, as it is written | `resources/list` |
//! | `shuyi://schema/<name>` | the schema `shuyi schema <name>` prints | `resources/list` |
//!
//! A page's or a guide's URI with `#<anchor>` answers that section.
//!
//! The skills are MCP's **skills extension** (`io.modelcontextprotocol/
//! skills`, SEP-2640): `skills/list` answers each with its `SKILL.md`'s
//! URI, its front matter as it is written, and the manifest of its files,
//! each with the SHA-256 of the bytes `resources/read` answers. A client
//! that speaks it lists them as its own skills (`shuyi:shuyi-input` in
//! Claude Code). The rest are plain resources.
//!
//! It all changes only with the engine, so it has no subscriptions and no
//! `listChanged`, and a client may keep it an hour ([`KEEP_MS`]).

use std::fmt::Write as _;

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::contract::docs::corpus;
use crate::skills::{self, Frontmatter, Pack, Skill};

/// The start of a skill file's URI.
pub const SKILL: &str = "skill://";
/// The start of a Learn page's URI.
pub const LEARN: &str = "shuyi://learn/";
/// The start of a direction guide's URI.
pub const GUIDES: &str = "shuyi://guides/";
/// The start of a schema's URI.
pub const SCHEMA: &str = "shuyi://schema/";
/// The type of a Markdown file: a skill's `.md` files, the Learn pages
/// and the guides.
pub const MARKDOWN: &str = "text/markdown";
/// The type of a skill's other files.
pub const PLAIN: &str = "text/plain";
/// The type of a schema.
pub const JSON: &str = "application/json";
/// How long a client may keep a list or a file: an hour, in milliseconds.
pub const KEEP_MS: u64 = 3_600_000;

/// The URI of the file `path` of the skill `name`.
fn skill_uri(name: &str, path: &str) -> String {
    format!("{SKILL}{name}/{path}")
}

/// `sha256:` and the SHA-256 of `bytes`, in lowercase hex.
fn digest(bytes: &[u8]) -> String {
    let mut out = String::from("sha256:");
    for byte in Sha256::digest(bytes) {
        // Writing to a `String` can't fail.
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// `skill`'s front matter as JSON, every field as it is written; none if
/// its `SKILL.md` has none that reads.
fn frontmatter(skill: &Skill) -> Option<Value> {
    let text = skill.text()?;
    let yaml = Frontmatter::yaml(&text).ok()?;
    serde_norway::from_str(yaml).ok()
}

/// `skill`'s entry in `skills/list`: its `SKILL.md`'s URI, its front
/// matter, and the manifest of its files.
fn entry(skill: &Skill) -> Option<Value> {
    let manifest: Vec<Value> = skill
        .files
        .iter()
        .map(|(path, bytes)| {
            json!({
                "uri": skill_uri(&skill.name, path),
                "digest": digest(bytes),
                "size": bytes.len(),
            })
        })
        .collect();
    Some(json!({
        "uri": skill_uri(&skill.name, skills::FILE),
        "frontmatter": frontmatter(skill)?,
        "resources": manifest,
    }))
}

/// The entries of `skills/list`: each skill of the pack, in name order.
pub fn skills() -> Vec<Value> {
    Pack::embedded().skills.iter().filter_map(entry).collect()
}

/// The skill whose `SKILL.md` is at `uri`, and the path of the file `uri`
/// names in it.
fn skill_of(uri: &str) -> Option<(Skill, String)> {
    let (name, path) = uri.strip_prefix(SKILL)?.split_once('/')?;
    let skill = Pack::embedded().skill(name)?.clone();
    Some((skill, path.to_owned()))
}

/// The `skills/get` entry of the skill whose `SKILL.md` is at `uri`, none
/// if there is no such skill.
pub fn skill(uri: &str) -> Option<Value> {
    let (skill, path) = skill_of(uri)?;
    if path != skills::FILE {
        return None;
    }
    entry(&skill)
}

/// The entries of `resources/list`: on the old protocol (not `stateless`)
/// each skill's `SKILL.md` first, for a client that doesn't speak the
/// skills extension; then the Learn pages in path order, then the
/// guides, each titled with its status, then the schemas.
pub fn list(stateless: bool) -> Vec<Value> {
    let mut out = Vec::new();
    if !stateless {
        for skill in Pack::embedded().skills {
            let Some(front) = frontmatter(&skill) else {
                continue;
            };
            out.push(json!({
                "uri": skill_uri(&skill.name, skills::FILE),
                "name": skill.name,
                "description": front["description"],
                "mimeType": MARKDOWN,
            }));
        }
    }
    let mut pages = corpus::learn_pages();
    pages.sort_by(|a, b| a.path.cmp(&b.path));
    for page in pages {
        out.push(json!({
            "uri": format!("{LEARN}{}", page.path),
            "name": page.path,
            "title": page.title,
            "mimeType": MARKDOWN,
        }));
    }
    for guide in corpus::guides() {
        out.push(json!({
            "uri": format!("{GUIDES}{}", guide.path),
            "name": guide.path,
            "title": corpus::guide_title(&guide),
            "mimeType": MARKDOWN,
        }));
    }
    for file in crate::contract::schemas() {
        let name = file.name.trim_end_matches(".json");
        out.push(json!({
            "uri": format!("{SCHEMA}{name}"),
            "name": name,
            "mimeType": JSON,
        }));
    }
    out
}

/// The text of the resource at `uri` and its type, none if there is none.
fn text(uri: &str) -> Option<(String, &'static str)> {
    if uri.starts_with(SKILL) {
        let (skill, path) = skill_of(uri)?;
        let bytes = skill.files.get(&path)?;
        // The bytes the manifest's digest was taken of, as they are.
        let text = String::from_utf8(bytes.clone()).ok()?;
        let markdown = std::path::Path::new(&path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"));
        return Some((text, if markdown { MARKDOWN } else { PLAIN }));
    }
    if let Some(name) = uri.strip_prefix(SCHEMA) {
        let file = crate::contract::schemas()
            .into_iter()
            .find(|file| file.name == format!("{name}.json"))?;
        return Some((file.text, JSON));
    }
    // `#<anchor>` answers that section, as `docs --read` does.
    let place = match uri.strip_prefix(GUIDES) {
        Some(guide) => format!("{}/{guide}", corpus::GUIDES_ROOT),
        None => format!("{}/{}", corpus::LEARN_ROOT, uri.strip_prefix(LEARN)?),
    };
    Some((corpus::read(&place).ok()?, MARKDOWN))
}

/// The result of `resources/read` of `uri`, none if there is no such
/// resource.
pub fn read(uri: &str) -> Option<Value> {
    let (text, mime) = text(uri)?;
    Some(json!({ "contents": [{ "uri": uri, "mimeType": mime, "text": text }] }))
}

#[cfg(test)]
mod tests;
