//! The corpus `docs` searches (ADR-0154, ADR-0293), cut into chunks: the
//! Learn pages, the direction guides and the skills at their `##` and `###`
//! headings, each row of the book's two tables of words (`WORD_TABLES`),
//! each example's `.rs` or `.md` file whole, each problem code's page, and
//! each module that is built. Every chunk is
//! text this `shuyi` embeds (`build.rs`), at the engine's revision it was
//! built from.
//!
//! A Learn page is read as its twin is (`cargo xtask llms`):
//! its front matter dropped, a `snippet` shortcode replaced by the code it
//! shows, a `shot` by its picture's alt text and caption, the bodies of
//! `newcomer`, `check` and `exercise` kept without their markers,
//! `engine_terms` replaced by appendix A's table, `install_line` by the
//! install script's one-liner on the engine's site, and `try_it` dropped.
//! [`learn_page`] is that text.

mod read;

pub use read::read;

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Deserialize;

use super::HitKind;
pub use super::example_text::example_text;
use crate::catalog::{self, Concerns, Status};
use crate::contract::codes;
use crate::skills::Pack;

/// The Learn pages, from `site/content/learn`.
static LEARN: &[(&str, &[u8])] = shuyi_embed::files!("learn");
/// The direction guides, from `docs/guides`.
static GUIDES: &[(&str, &[u8])] = shuyi_embed::files!("guides");
/// The book's snippets, from `site/snippets`.
static SNIPPETS: &[(&str, &[u8])] = shuyi_embed::files!("snippets");
/// The tutorial's steps' files a snippet shows, from `site/tutorial`.
static TUTORIAL: &[(&str, &[u8])] = shuyi_embed::files!("tutorial");
/// The examples' `.md` and `.rs` files as they are, from `examples`
/// through `build.rs`.
static EXAMPLES: &[(&str, &[u8])] = shuyi_embed::files!("examples");

/// Where the Learn pages are in the engine's repository.
pub const LEARN_ROOT: &str = "site/content/learn";
/// Where the direction guides are.
pub const GUIDES_ROOT: &str = "docs/guides";
/// Where the skills are.
pub const SKILLS_ROOT: &str = "skills";
/// Where the examples are.
pub const EXAMPLES_ROOT: &str = "examples";
/// Where the problem codes' pages are.
pub const CODES_ROOT: &str = "crates/cli/errors";

/// The bytes of the embedded tables the corpus reads, together: the
/// Learn pages with the guides, the snippets, the tutorial's files and the
/// examples'.
pub fn embedded_bytes() -> [(&'static str, usize); 4] {
    let size = |table: &[(&str, &[u8])]| table.iter().map(|(_, bytes)| bytes.len()).sum();
    [
        ("learn", size(LEARN) + size(GUIDES)),
        ("snippets", size(SNIPPETS)),
        ("tutorial", size(TUTORIAL)),
        ("examples", size(EXAMPLES)),
    ]
}

/// One chunk of the corpus: what a hit names.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Chunk {
    /// What it is from.
    pub kind: HitKind,
    /// Its title: the page's or skill's, and its heading's.
    pub title: String,
    /// Its source in the engine's repository (`site/content/learn/book/actions.md`).
    pub path: String,
    /// Its heading's anchor, Zola's slug of it; none for a page's start.
    pub anchor: Option<String>,
    /// The URL of its Learn page's Markdown twin.
    pub url: Option<String>,
    /// Its place in its file, from 0.
    pub position: u32,
    /// Its text, without its heading.
    pub text: String,
}

/// A Learn page, cleaned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Page {
    /// Its path under `site/content/learn` (`book/actions.md`).
    pub path: String,
    /// Its title, from its front matter.
    pub title: String,
    /// Its body as its twin reads (the module's docs).
    pub text: String,
    /// The shortcodes cleaning didn't know, or couldn't expand, each with
    /// why: none in a page the corpus reads right.
    pub unknown: Vec<String>,
}

/// A part of a page cut at its headings.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Section {
    /// Its heading's text, none for the text before the first heading.
    pub heading: Option<String>,
    /// Its anchor: Zola's slug of its heading, made unique in its page.
    pub anchor: Option<String>,
    /// Its text after its heading.
    pub text: String,
}

/// Whether `path`'s extension is `extension`, in any case.
fn has_extension(path: &str, extension: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

/// A file of `table` at `path`, as text with LF line ends.
fn text_of(table: &[(&str, &[u8])], path: &str) -> Option<String> {
    table
        .binary_search_by(|(p, _)| (*p).cmp(path))
        .ok()
        .map(|at| String::from_utf8_lossy(table[at].1).replace("\r\n", "\n"))
}

/// The front matter's fields the corpus reads.
#[derive(Debug, Default, Deserialize)]
struct Front {
    title: Option<String>,
}

/// `source` without its TOML front matter (`+++` … `+++`), and its title.
fn split_front(source: &str) -> (Option<String>, &str) {
    let Some(rest) = source.strip_prefix("+++\n") else {
        return (None, source);
    };
    let Some(end) = rest.find("\n+++") else {
        return (None, source);
    };
    let front: Front = toml_edit::de::from_str(&rest[..end]).unwrap_or_default();
    let body = rest[end + 4..].trim_start_matches('\n');
    (front.title, body)
}

/// The Learn page at `path` under `site/content/learn`, cleaned.
pub fn learn_page(path: &str) -> Option<Page> {
    if !has_extension(path, "md") {
        return None;
    }
    let source = text_of(LEARN, path)?;
    let (title, body) = split_front(&source);
    let (text, unknown) = clean(body, &embedded_file);
    Some(Page {
        path: path.to_owned(),
        title: title.unwrap_or_else(|| path.to_owned()),
        text,
        unknown,
    })
}

/// The direction guide at `path` under `docs/guides` (`isometric.md`): its
/// `#` heading, and the rest of its text as it is written.
pub fn guide(path: &str) -> Option<Page> {
    let source = text_of(GUIDES, path)?;
    let (title, text) = source.strip_prefix("# ")?.split_once('\n')?;
    Some(Page {
        path: path.to_owned(),
        title: title.trim().to_owned(),
        text: text.trim().to_owned(),
        unknown: Vec::new(),
    })
}

/// Every direction guide, in path order, the guides' own page
/// (`README.md`) among them.
pub fn guides() -> Vec<Page> {
    GUIDES.iter().filter_map(|(path, _)| guide(path)).collect()
}

/// `guide`'s title with its status, as its `Status:` line says it:
/// `Isometric (planned)`. Its title alone if it has none, as the guides'
/// own page.
pub fn guide_title(guide: &Page) -> String {
    match guide
        .text
        .lines()
        .find_map(|line| line.strip_prefix("- **Status:** "))
    {
        Some(status) => format!("{} ({})", guide.title, status.trim()),
        None => guide.title.clone(),
    }
}

/// Every Learn page, in path order.
pub fn learn_pages() -> Vec<Page> {
    LEARN
        .iter()
        .filter_map(|(path, _)| learn_page(path))
        .collect()
}

/// A snippet's file: of `site/tutorial/<step>/` with `step`, else of
/// `site/snippets/`.
fn embedded_file(step: Option<&str>, file: &str) -> Option<String> {
    match step {
        Some(step) => text_of(TUTORIAL, &format!("{step}/{file}")),
        None => text_of(SNIPPETS, file),
    }
}

/// The other engines' words, appendix A's table.
const ENGINE_TERMS: &str = include_str!(concat!(env!("OUT_DIR"), "/engine-terms.toml"));

/// A row of `engine-terms.toml`, the columns the table shows.
#[derive(Debug, Deserialize)]
struct Term {
    shuyi: String,
    godot: String,
    unity: String,
    bevy: String,
    gamemaker: String,
    pico8: String,
}

/// `engine-terms.toml`'s rows.
#[derive(Debug, Deserialize)]
struct Terms {
    #[serde(default)]
    term: Vec<Term>,
}

/// The `install_line` shortcode: the install script's
/// one-liner on the engine's site, as a code block, `shell="sh"` or
/// `shell="powershell"`.
fn install_line(args: &str) -> Result<String, String> {
    let site = crate::contract::new::ENGINE_SITE;
    match args.split_whitespace().collect::<String>().as_str() {
        "shell=\"sh\"" => Ok(format!("```bash\ncurl -fsSL {site}/install.sh | sh\n```")),
        "shell=\"powershell\"" => Ok(format!("```powershell\nirm {site}/install.ps1 | iex\n```")),
        _ => Err(format!(
            "install_line: it takes `shell=\"sh\"` or `shell=\"powershell\"`, and was given `{args}`"
        )),
    }
}

/// The `engine_terms` shortcode: appendix A's table, from `terms` (the
/// TOML of `site/data/engine-terms.toml`), as its twin writes it.
fn engine_terms(terms: &str) -> Result<String, String> {
    let terms: Terms = toml_edit::de::from_str(terms).map_err(|e| format!("engine_terms: {e}"))?;
    let mut out = String::from(
        "| Shuyi Engine | Godot | Unity | Bevy | GameMaker | PICO-8 |\n\
         | ------------ | ----- | ----- | ---- | --------- | ------ |",
    );
    for t in terms.term {
        let _ = write!(
            out,
            "\n| {} | {} | {} | {} | {} | {} |",
            t.shuyi, t.godot, t.unity, t.bevy, t.gamemaker, t.pico8
        );
    }
    Ok(out)
}

/// The blocks whose body is kept, and their markers dropped.
const BLOCKS: [&str; 3] = ["newcomer", "check", "exercise"];

/// `body`, a Learn page's, with its shortcodes as its twin reads them
/// (the module's docs), `file` giving a snippet's file; and each shortcode
/// it couldn't read, with why.
pub fn clean(
    body: &str,
    file: &dyn Fn(Option<&str>, &str) -> Option<String>,
) -> (String, Vec<String>) {
    let mut out = String::with_capacity(body.len());
    let mut unknown = Vec::new();
    let mut at = 0;
    let mut last_open = None;
    while let Some(found) = body.as_bytes()[at..]
        .windows(2)
        .position(|pair| pair[0] == b'{' && matches!(pair[1], b'{' | b'%'))
    {
        // Each turn reads on past the last opener: a turn that went back
        // would loop for ever, `out` growing until memory ran out.
        debug_assert!(
            last_open.is_none_or(|last| at > last),
            "clean went back to byte {at}"
        );
        let open = at + found;
        last_open = Some(open);
        let opener = &body[open..open + 2];
        let closer = if opener == "{{" { "}}" } else { "%}" };
        out.push_str(&body[at..open]);
        let after = &body[open + 2..];
        // The escaped form, `{{/*` … `*/}}`: plain text.
        if let Some(inner) = after.strip_prefix("/*")
            && let Some(end) = inner.find(&format!("*/{closer}"))
        {
            out.push_str(opener);
            out.push_str(&inner[..end]);
            out.push_str(closer);
            at = open + 4 + end + 2 + closer.len();
            continue;
        }
        if opener == "{%"
            && let Some(rest) = after.trim_start().strip_prefix("end")
            && let Some(rest) = rest.trim_start().strip_prefix("%}")
        {
            at = body.len() - rest.len();
            continue;
        }
        let Some((name, args, len)) = call(after, closer) else {
            out.push_str(opener);
            at = open + 2;
            continue;
        };
        at = open + 2 + len;
        match (opener, name) {
            ("{{", "snippet") => match snippet(args, file) {
                Ok(code) => out.push_str(&code),
                Err(e) => unknown.push(e),
            },
            ("{{", "shot") => match shot(args) {
                Ok(picture) => out.push_str(&picture),
                Err(e) => unknown.push(e),
            },
            ("{{", "try_it") => {}
            ("{{", "install_line") => match install_line(args) {
                Ok(code) => out.push_str(&code),
                Err(e) => unknown.push(e),
            },
            ("{{", "engine_terms") => match engine_terms(ENGINE_TERMS) {
                Ok(table) => out.push_str(&table),
                Err(e) => unknown.push(e),
            },
            ("{%", block) if BLOCKS.contains(&block) => {}
            _ => unknown.push(format!(
                "the shortcode `{name}` has no reading in the corpus"
            )),
        }
    }
    out.push_str(&body[at..]);
    (out, unknown)
}

/// The shortcode call after an opener: its name, its arguments and its
/// length to the end of `closer`; none when it isn't one.
fn call<'a>(after: &'a str, closer: &str) -> Option<(&'a str, &'a str, usize)> {
    let trimmed = after.trim_start();
    let name_len = trimmed
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(trimmed.len());
    let name = &trimmed[..name_len];
    let rest = trimmed[name_len..].trim_start();
    if name.is_empty() || !rest.starts_with('(') {
        return None;
    }
    let mut quote = None;
    let mut close = None;
    for (at, c) in rest.char_indices().skip(1) {
        match quote {
            Some(q) if c == q => quote = None,
            None if matches!(c, '"' | '\'' | '`') => quote = Some(c),
            None if c == ')' => {
                close = Some(at);
                break;
            }
            _ => {}
        }
    }
    let close = close?;
    let tail = rest[close + 1..].trim_start();
    let tail = tail.strip_prefix(closer)?;
    Some((name, &rest[1..close], after.len() - tail.len()))
}

/// A shortcode's arguments, `name=value` split by commas, a value quoted
/// or bare; none when they can't be read.
fn arguments(args: &str) -> Option<Vec<(&str, &str)>> {
    let mut out = Vec::new();
    let mut rest = args.trim();
    while !rest.is_empty() {
        let eq = rest.find('=')?;
        let key = rest[..eq].trim();
        let value = rest[eq + 1..].trim_start();
        let (value, after) = if let Some(q @ ('"' | '\'' | '`')) = value.chars().next() {
            let end = value[1..].find(q)?;
            (&value[1..=end], &value[end + 2..])
        } else {
            let end = value.find(',').unwrap_or(value.len());
            (value[..end].trim(), &value[end..])
        };
        out.push((key, value));
        let after = after.trim_start();
        rest = after.strip_prefix(',').unwrap_or(after).trim_start();
    }
    Some(out)
}

/// The `snippet` shortcode with `args`: its file's lines (between its
/// `anchor`'s marks, if it names one, without other anchors' marks) as a
/// fenced block in its `language`.
fn snippet(
    args: &str,
    file: &dyn Fn(Option<&str>, &str) -> Option<String>,
) -> Result<String, String> {
    let read = arguments(args).ok_or_else(|| format!("snippet: can't read `{args}`"))?;
    let (mut name, mut anchor, mut language, mut step) = (None, None, "rust", None);
    for (key, value) in read {
        match key {
            "file" => name = Some(value),
            "anchor" => anchor = Some(value),
            "language" => language = value,
            "step" => step = Some(value),
            _ => return Err(format!("snippet: no argument `{key}`")),
        }
    }
    let name = name.ok_or("snippet: no `file`")?;
    let source = file(step, name).ok_or_else(|| format!("snippet: no file {name}"))?;
    let lines = match anchor {
        Some(anchor) => anchored(&source, anchor)
            .ok_or_else(|| format!("snippet: no anchor {anchor} in {name}"))?,
        None => source.split('\n').filter(|line| !is_mark(line)).collect(),
    };
    Ok(format!("```{language}\n{}\n```", lines.join("\n")))
}

/// The `shot` shortcode with `args`: a picture of an example, as the
/// twin's image, its `alt` text and its `caption` in italics under it, if
/// it has one. The picture's file isn't read: the site's build checks it.
fn shot(args: &str) -> Result<String, String> {
    let read = arguments(args).ok_or_else(|| format!("shot: can't read `{args}`"))?;
    let (mut example, mut name, mut alt, mut caption) = (None, None, None, None);
    for (key, value) in read {
        match key {
            "example" => example = Some(value),
            "name" => name = Some(value),
            "alt" => alt = Some(value),
            "caption" => caption = Some(value),
            _ => return Err(format!("shot: no argument `{key}`")),
        }
    }
    let (Some(example), Some(name), Some(alt)) = (example, name, alt) else {
        return Err("shot: it takes `example`, `name` and `alt`".to_owned());
    };
    let caption = caption
        .filter(|caption| !caption.is_empty())
        .map_or_else(String::new, |caption| format!("\n\n*{caption}*"));
    Ok(format!("![{alt}](/shots/{example}/{name}.png){caption}"))
}

/// Whether `line` is an anchor's mark.
fn is_mark(line: &str) -> bool {
    let bare = line.trim();
    bare.starts_with("// ANCHOR: ") || bare.starts_with("// ANCHOR_END: ")
}

/// The lines of `source` inside its first `anchor`, without other marks.
fn anchored<'a>(source: &'a str, anchor: &str) -> Option<Vec<&'a str>> {
    let begin = format!("// ANCHOR: {anchor}");
    let end = format!("// ANCHOR_END: {anchor}");
    let mut lines = Vec::new();
    let mut inside = false;
    for line in source.split('\n') {
        let bare = line.trim();
        if inside {
            if bare == end {
                return Some(lines);
            }
            if !is_mark(line) {
                lines.push(line);
            }
        } else if bare == begin {
            inside = true;
        }
    }
    None
}

/// Zola's slug of a heading's Markdown `heading`: its text (code, links'
/// words, no emphasis) lowercased, each run of other characters a `-`.
pub fn slug(heading: &str) -> String {
    let mut text = String::new();
    let mut chars = heading.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            // A link's target is no part of its text.
            ']' if chars.peek() == Some(&'(') => {
                for c in chars.by_ref() {
                    if c == ')' {
                        break;
                    }
                }
            }
            '`' | '*' | '[' | ']' => {}
            _ => text.push(c),
        }
    }
    let mut slug = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() {
            slug.extend(c.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

/// The heading `line` starts, of level 2 or 3: its text.
fn heading_of(line: &str) -> Option<&str> {
    let text = line
        .strip_prefix("### ")
        .or_else(|| line.strip_prefix("## "))?;
    Some(text.trim().trim_end_matches('#').trim_end())
}

/// Whether `line` opens or closes a fenced code block.
fn is_fence(line: &str) -> bool {
    let bare = line.trim_start();
    bare.starts_with("```") || bare.starts_with("~~~")
}

/// The `##` and `###` headings of `text`, outside fenced code, in order.
pub fn headings(text: &str) -> Vec<&str> {
    let mut fenced = false;
    let mut out = Vec::new();
    for line in text.lines() {
        if is_fence(line) {
            fenced = !fenced;
        } else if !fenced && let Some(heading) = heading_of(line) {
            out.push(heading);
        }
    }
    out
}

/// A `##` or `###` heading outside fenced code.
struct Heading<'a> {
    /// Its line, from 0.
    line: usize,
    /// 2 or 3.
    level: usize,
    text: &'a str,
    /// Zola's: an anchor met twice gets `-1`, `-2` …
    anchor: String,
}

/// The headings of `text`, in order.
fn anchored_headings(text: &str) -> Vec<Heading<'_>> {
    let mut out = Vec::new();
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut fenced = false;
    for (at, line) in text.lines().enumerate() {
        if is_fence(line) {
            fenced = !fenced;
        } else if !fenced && let Some(heading) = heading_of(line) {
            let base = slug(heading);
            let count = seen.entry(base.clone()).or_insert(0);
            let anchor = if *count == 0 {
                base
            } else {
                format!("{base}-{count}")
            };
            *count += 1;
            out.push(Heading {
                line: at,
                level: line.len() - line.trim_start_matches('#').len(),
                text: heading,
                anchor,
            });
        }
    }
    out
}

/// `text` cut at its `##` and `###` headings outside fenced code: the
/// text before the first, then each heading's.
pub fn sections(text: &str) -> Vec<Section> {
    let mut out = vec![Section {
        heading: None,
        anchor: None,
        text: String::new(),
    }];
    let mut headings = anchored_headings(text).into_iter().peekable();
    for (at, line) in text.lines().enumerate() {
        if let Some(heading) = headings.next_if(|h| h.line == at) {
            out.push(Section {
                heading: Some(heading.text.to_owned()),
                anchor: Some(heading.anchor),
                text: String::new(),
            });
        } else if let Some(last) = out.last_mut() {
            last.text.push_str(line);
            last.text.push('\n');
        }
    }
    for section in &mut out {
        section.text = section.text.trim().to_owned();
    }
    out
}

/// The URL of the twin of the Learn page at `path` under
/// `site/content/learn`: Zola's URL of `learn/<path>` with `index.md`.
pub fn twin_url(path: &str) -> String {
    let stem = path.strip_suffix(".md").unwrap_or(path);
    let mut parts: Vec<&str> = std::iter::once("learn").chain(stem.split('/')).collect();
    if matches!(parts.last(), Some(&("_index" | "index"))) {
        parts.pop();
    }
    format!(
        "{}/{}/index.md",
        crate::contract::new::ENGINE_SITE,
        parts.join("/")
    )
}

/// Chunks of `sections`, of kind `kind` from `path`, titled `title` and
/// each heading after it; a section with neither heading nor text is left
/// out.
fn chunked(
    kind: HitKind,
    title: &str,
    path: &str,
    url: Option<&str>,
    sections: Vec<Section>,
) -> Vec<Chunk> {
    sections
        .into_iter()
        .filter(|s| s.heading.is_some() || !s.text.is_empty())
        .enumerate()
        .map(|(position, s)| Chunk {
            kind,
            title: s
                .heading
                .as_ref()
                .map_or_else(|| title.to_owned(), |h| format!("{title}: {h}")),
            path: path.to_owned(),
            anchor: s.anchor,
            url: url.map(str::to_owned),
            position: u32::try_from(position).unwrap_or(u32::MAX),
            text: s.text,
        })
        .collect()
}

/// The Learn pages whose tables are lists of words, each row a chunk of its
/// own, and whether a row is read with its table's header: the glossary's
/// cells speak for themselves, and the other engines' are named by it.
const WORD_TABLES: [(&str, bool); 2] = [
    ("book/from-another-engine.md", true),
    ("book/glossary.md", false),
];

/// The chunks of a Learn page.
fn learn_chunks(page: &Page) -> Vec<Chunk> {
    let path = format!("{LEARN_ROOT}/{}", page.path);
    let url = twin_url(&page.path);
    let chunks = chunked(
        HitKind::Learn,
        &page.title,
        &path,
        Some(&url),
        sections(&page.text),
    );
    match WORD_TABLES.iter().find(|(path, _)| *path == page.path) {
        Some(&(_, header)) => with_rows(&page.title, chunks, header),
        None => chunks,
    }
}

/// `chunks`, of the page titled `page`, with each row of their tables a
/// chunk after its section's, titled by its first cell; its text is the
/// row, under its table's head if `header`. A section that was its table
/// alone leaves only the rows.
fn with_rows(page: &str, chunks: Vec<Chunk>, header: bool) -> Vec<Chunk> {
    let mut out = Vec::new();
    for mut section in chunks {
        let (table, prose): (Vec<&str>, Vec<&str>) = section
            .text
            .lines()
            .partition(|line| line.starts_with("| "));
        // The head is the table's first two lines, its names and its rule.
        let rows: Vec<Chunk> = table
            .iter()
            .skip(2)
            .map(|row| {
                let word = row.trim_start_matches("| ").split(" | ").next();
                let word = word.unwrap_or_default();
                // Without the chapters that explain it: `([2](…))`.
                let word = word.split_once(" ([").map_or(word, |(word, _)| word);
                Chunk {
                    title: format!("{page}: {word}"),
                    text: if header {
                        [table[0], table[1], row].join("\n")
                    } else {
                        (*row).to_owned()
                    },
                    ..section.clone()
                }
            })
            .collect();
        prose.join("\n").trim().clone_into(&mut section.text);
        if rows.is_empty() || !section.text.is_empty() {
            out.push(section);
        }
        out.extend(rows);
    }
    for (position, chunk) in out.iter_mut().enumerate() {
        chunk.position = u32::try_from(position).unwrap_or(u32::MAX);
    }
    out
}

/// The chunks of a direction guide, each titled with its status.
fn guide_chunks(guide: &Page) -> Vec<Chunk> {
    chunked(
        HitKind::Guide,
        &guide_title(guide),
        &format!("{GUIDES_ROOT}/{}", guide.path),
        None,
        sections(&guide.text),
    )
}

/// The chunks of the modules of `concerns` that are built (`ready` or
/// `building`), by crate: what each answers, and the command that turns it
/// on. Its anchor is its crate's name.
fn module_chunks(concerns: &Concerns) -> Vec<Chunk> {
    let mut built: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for concern in &concerns.concerns {
        for answer in &concern.answers {
            if answer.by != "default" && matches!(answer.status, Status::Ready | Status::Building) {
                built.entry(&answer.by).or_default().push(format!(
                    "{}: {} ({})",
                    concern.name,
                    answer.name,
                    answer.status.name()
                ));
            }
        }
    }
    built
        .into_iter()
        .enumerate()
        .map(|(position, (name, answers))| Chunk {
            kind: HitKind::Module,
            title: format!("{name}, a module"),
            path: catalog::CONCERNS.to_owned(),
            anchor: Some(name.to_owned()),
            url: None,
            position: u32::try_from(position).unwrap_or(u32::MAX),
            text: format!(
                "{}\n\nA module of the engine, off until a game turns it on: `cargo shuyi add \
                 {}`. `cargo shuyi modules` lists them all.",
                answers.join("\n"),
                catalog::feature_of(name)
            ),
        })
        .collect()
}

/// A skill's `SKILL.md` without its YAML front matter, and its
/// description.
fn skill_body(text: &str) -> (Option<String>, &str) {
    let Some(rest) = text.strip_prefix("---\n") else {
        return (None, text);
    };
    let Some(end) = rest.find("\n---") else {
        return (None, text);
    };
    let description = rest[..end].lines().find_map(|line| {
        line.strip_prefix("description:")
            .map(|d| d.trim().trim_matches('"').to_owned())
    });
    (description, rest[end + 4..].trim_start_matches('\n'))
}

/// The chunks of the skill pack: each `SKILL.md` cut at its headings, its
/// title its `#` heading and its description at its start; each other
/// `.md` file one chunk.
fn skill_chunks(pack: &Pack) -> Vec<Chunk> {
    let mut out = Vec::new();
    for skill in &pack.skills {
        for (file, bytes) in &skill.files {
            if !has_extension(file, "md") {
                continue;
            }
            let text = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
            let path = format!("{SKILLS_ROOT}/{}/{file}", skill.name);
            if file != crate::skills::FILE {
                let title = format!("{}: {file}", skill.name);
                out.push(Chunk {
                    kind: HitKind::Skill,
                    title,
                    path,
                    anchor: None,
                    url: None,
                    position: 0,
                    text: text.trim().to_owned(),
                });
                continue;
            }
            let (description, body) = skill_body(&text);
            let (heading, body) = match body.strip_prefix("# ") {
                Some(rest) => {
                    let (heading, body) = rest.split_once('\n').unwrap_or((rest, ""));
                    (Some(heading.trim()), body)
                }
                None => (None, body),
            };
            let title = match heading {
                Some(heading) => format!("{}: {heading}", skill.name),
                None => skill.name.clone(),
            };
            let mut parts = sections(body);
            if let (Some(description), Some(first)) = (description, parts.first_mut()) {
                format!("{description}\n\n{}", first.text)
                    .trim()
                    .clone_into(&mut first.text);
            }
            out.extend(chunked(HitKind::Skill, &title, &path, None, parts));
        }
    }
    out
}

/// The chunks of the examples: each `.rs` file's [`example_text`], each
/// `.md` file whole.
fn example_chunks() -> Vec<Chunk> {
    let mut out = Vec::new();
    for (path, bytes) in EXAMPLES {
        if !has_extension(path, "rs") && !has_extension(path, "md") {
            continue;
        }
        out.push(Chunk {
            kind: HitKind::Example,
            title: (*path).to_owned(),
            path: format!("{EXAMPLES_ROOT}/{path}"),
            anchor: None,
            url: None,
            position: 0,
            text: {
                let source = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
                if has_extension(path, "rs") {
                    example_text(&source)
                } else {
                    source.trim().to_owned()
                }
            },
        });
    }
    out
}

/// The chunks of the problem codes: each one's page.
fn code_chunks() -> Vec<Chunk> {
    codes::TABLE
        .iter()
        .map(|entry| {
            let code = entry.code.0;
            Chunk {
                kind: HitKind::Code,
                title: format!("{code}: {}", entry.title),
                path: format!("{CODES_ROOT}/{code}.md"),
                anchor: None,
                url: None,
                position: 0,
                text: format!(
                    "{}\n\n{} ({})\n\n{}",
                    entry.page.replace("\r\n", "\n").trim(),
                    entry.name,
                    entry.class.name(),
                    entry.help
                ),
            }
        })
        .collect()
}

/// Every chunk of the corpus, by source path, then position.
pub fn chunks() -> Vec<Chunk> {
    let mut out: Vec<Chunk> = learn_pages().iter().flat_map(learn_chunks).collect();
    out.extend(guides().iter().flat_map(guide_chunks));
    // `docs/modules.ron` always reads: a test of the catalog holds it.
    out.extend(Concerns::embedded().map_or_else(|_| Vec::new(), |read| module_chunks(&read)));
    out.extend(skill_chunks(&Pack::embedded()));
    out.extend(example_chunks());
    out.extend(code_chunks());
    out.sort_by(|a, b| (&a.path, a.position).cmp(&(&b.path, b.position)));
    out
}

#[cfg(test)]
mod tests;
