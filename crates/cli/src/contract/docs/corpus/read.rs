//! What `docs --read` and `resources/read` open (ticket 4072): a file of
//! the corpus by the path a hit prints, whole or one section of it. Only
//! what `shuyi` embeds is read, never a file on disk.

use super::{
    CODES_ROOT, EXAMPLES, EXAMPLES_ROOT, GUIDES, GUIDES_ROOT, LEARN, LEARN_ROOT, SKILLS_ROOT,
    anchored_headings, code_chunks, guide, has_extension, learn_page, module_chunks, text_of,
};
use crate::catalog::{self, Concerns};
use crate::skills::Pack;

/// The names a miss is answered with.
const NEAREST: usize = 3;

/// The text at `place`, a `path` or a `path#anchor` as a hit prints it:
/// the file whole (a Learn page or a guide as `# <title>`, then its text),
/// or the anchor's section, from its heading to the next one of its level
/// or higher. An `Err` says what there is none of, and the nearest names.
pub fn read(place: &str) -> Result<String, String> {
    let (path, anchor) = match place.split_once('#') {
        Some((path, anchor)) => (path, Some(anchor)),
        None => (place, None),
    };
    // A module has no heading of its own: its anchor is its chunk.
    if path == catalog::CONCERNS
        && let Some(anchor) = anchor
    {
        return module(anchor);
    }
    let text = file(path).ok_or_else(|| {
        let paths = paths();
        format!(
            "no `{path}` in the docs; the nearest: {}",
            nearest(path, paths.iter().map(String::as_str))
        )
    })?;
    let Some(anchor) = anchor else {
        return Ok(text);
    };
    let headings = if has_extension(path, "md") {
        anchored_headings(&text)
    } else {
        Vec::new()
    };
    let Some(at) = headings.iter().position(|h| h.anchor == anchor) else {
        return Err(if headings.is_empty() {
            format!("`{path}` has no sections: read it without `#{anchor}`")
        } else {
            format!(
                "no `#{anchor}` in `{path}`; the nearest: {}",
                nearest(anchor, headings.iter().map(|h| h.anchor.as_str()))
            )
        });
    };
    let level = headings[at].level;
    let end = headings[at + 1..]
        .iter()
        .find(|h| h.level <= level)
        .map_or(usize::MAX, |h| h.line);
    let lines: Vec<&str> = text.lines().take(end).skip(headings[at].line).collect();
    Ok(lines.join("\n").trim_end().to_owned())
}

/// The file at `path`, whole.
fn file(path: &str) -> Option<String> {
    let under = |root: &str| path.strip_prefix(root)?.strip_prefix('/');
    let titled = |page: super::Page| format!("# {}\n\n{}", page.title, page.text);
    if let Some(page) = under(LEARN_ROOT) {
        learn_page(page).map(titled)
    } else if let Some(file) = under(GUIDES_ROOT) {
        guide(file).map(titled)
    } else if let Some(skill) = under(SKILLS_ROOT) {
        let (name, file) = skill.split_once('/')?;
        let pack = Pack::embedded();
        let bytes = pack.skill(name)?.files.get(file)?;
        Some(String::from_utf8(bytes.clone()).ok()?.replace("\r\n", "\n"))
    } else if let Some(file) = under(EXAMPLES_ROOT) {
        text_of(EXAMPLES, file)
    } else if path == catalog::CONCERNS {
        Some(catalog::EMBEDDED.replace("\r\n", "\n"))
    } else {
        under(CODES_ROOT)?;
        code_chunks()
            .into_iter()
            .find(|c| c.path == path)
            .map(|c| format!("# {}\n\n{}", c.title, c.text))
    }
}

/// The module `name`'s chunk, under its title.
fn module(name: &str) -> Result<String, String> {
    let chunks = Concerns::embedded().map_or_else(|_| Vec::new(), |read| module_chunks(&read));
    chunks
        .iter()
        .find(|c| c.anchor.as_deref() == Some(name))
        .map(|c| format!("# {}\n\n{}", c.title, c.text))
        .ok_or_else(|| {
            format!(
                "no module `{name}` in `{}`; the nearest: {}",
                catalog::CONCERNS,
                nearest(name, chunks.iter().filter_map(|c| c.anchor.as_deref()))
            )
        })
}

/// Every path [`read`] takes.
fn paths() -> Vec<String> {
    let under = |root: &'static str, table: &'static [(&str, &[u8])]| {
        table
            .iter()
            .filter(|(p, _)| has_extension(p, "md") || has_extension(p, "rs"))
            .map(move |(p, _)| format!("{root}/{p}"))
    };
    let mut out: Vec<String> = under(LEARN_ROOT, LEARN)
        .chain(under(GUIDES_ROOT, GUIDES))
        .chain(under(EXAMPLES_ROOT, EXAMPLES))
        .collect();
    for skill in &Pack::embedded().skills {
        out.extend(
            skill
                .files
                .keys()
                .map(|file| format!("{SKILLS_ROOT}/{}/{file}", skill.name)),
        );
    }
    out.extend(code_chunks().into_iter().map(|c| c.path));
    out.push(catalog::CONCERNS.to_owned());
    out
}

/// The [`NEAREST`] of `names` to `said`, quoted: those that end in it as a
/// whole name first (`rules.rs`), then by how few letters differ.
fn nearest<'a>(said: &str, names: impl Iterator<Item = &'a str>) -> String {
    let tail = format!("/{said}");
    let mut ranked: Vec<(bool, usize, &str)> = names
        .map(|name| (!name.ends_with(&tail), distance(said, name), name))
        .collect();
    ranked.sort_unstable();
    let quoted: Vec<String> = ranked
        .iter()
        .take(NEAREST)
        .map(|(_, _, name)| format!("`{name}`"))
        .collect();
    quoted.join(", ")
}

/// The Levenshtein distance from `a` to `b`, in characters.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, from) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, to) in b.iter().enumerate() {
            let swapped = corner + usize::from(from != *to);
            corner = row[j + 1];
            row[j + 1] = swapped.min(row[j] + 1).min(corner + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests;
