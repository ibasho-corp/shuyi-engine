//! `cargo xtask llms`: the docs in the shape agents read best (ticket 2808,
//! <https://llmstxt.org/>), written into Zola's output after `zola build`:
//!
//! - a Markdown twin of every Learn page (`site/content/learn/`, drafts
//!   aside) at its URL with `index.md` on the end: its title, a `Source:`
//!   line, then its text with each `snippet` shortcode replaced by the code
//!   it shows, each `try_it` and `shot` by its pictures as images,
//!   `engine_terms` by appendix A's table, and its links made absolute;
//! - `llms.txt`, the index an agent reads first, under
//!   [`INDEX_BUDGET_BYTES`] (ticket 4413): `site/llms-header.md`, the
//!   version and the commit, then a line per topic, per section whose pages
//!   are read one at a time (that section's twin ends with their list), the
//!   contract, the API, the released versions' copies and the optional
//!   reading;
//! - `llms/<id>.md`: Learn by topic, a file for each part of
//!   `site/data/doc-parts.toml` ([`parts`]);
//! - `llms/api.md`: the API docs' links (the crates of `site/data/api.toml`,
//!   the list `cargo xtask api-text` writes from, which this command holds
//!   to the packages under `crates/`, ticket 3955);
//! - `llms-full.txt`: every twin in one file, to download, which a release
//!   attaches; a section with
//!   `extra.lookup` (the problem codes, the guides) is its own page and a
//!   list of its pages' links; a table's rows whose `New to` cell names only the
//!   newcomers it leaves out go too (the glossary's, ticket 2886);
//! - the contract's schemas at `/contract/schemas/v<N>/`, with an index.
//!
//! The URL rule is Zola's for names already in slug form, and only that: a
//! page that sets `slug` or `path`, or a name not in slug form, is an
//! error, and so is a shortcode this file doesn't expand. A shortcode added
//! to Learn needs its expansion here.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::Command;

use pulldown_cmark::{Event, LinkType, Options as Extensions, Parser, Tag, TagEnd};

use crate::context::thousands;
use crate::text_budget::Verdict;
use crate::{api_text, book, tries};

mod growth;
mod new_to;
mod parts;
#[cfg(test)]
mod tests;

use growth::{Before, Weight};
pub use growth::learn_at;
use parts::{Held, Part};

/// The most `llms.txt` may weigh, in bytes: about 2 500 tokens at four
/// bytes each. An agent reads it whole before it knows what it needs.
const INDEX_BUDGET_BYTES: usize = 10_000;

/// The repository, as GitHub's addresses name it.
const REPO: &str = "ibasho-corp/shuyi-engine";
/// Zola's content, from the repository's root.
const CONTENT: &str = "site/content";
/// The book's Codespace (ticket 2837, ADR-0126 §1), which each step's page
/// links beside **Play this step**: `site/config.toml`'s `extra.codespace`,
/// which `templates/chapter.html` reads.
const CODESPACE: &str = "https://codespaces.new/ibasho-corp/shuyi-engine?devcontainer_path=.devcontainer/book/devcontainer.json&machine=basicLinux32gb";
/// Learn's folder, from [`CONTENT`], as a section's folder is written.
const LEARN: &str = "learn/";
/// The newcomers whom `llms-full.txt` leaves out, a page written whole for
/// one (`extra.newcomer`) and a passage marked for one alike: an agent
/// programs, knows how games are made and knows Rust (ADR-0090 §5). It is
/// new to Shuyi, so `shuyi` stays in.
/// A project's pages (a section with `extra.project = true`) are left out
/// too: a project teaches people from nothing, and an agent has the
/// chapters, the API docs and the steps' sources (ticket 2818). So are the
/// how-to pages (a section with `extra.skills = true`): an agent has the
/// skills themselves (ticket 2843). All keep their twins, which their
/// section's twin lists.
const NOT_FOR_AGENTS: [&str; 3] = ["programming", "games", "rust"];
/// The book's code, which the `snippet` shortcode reads.
const SNIPPETS: &str = "site/snippets";
/// The start of `llms.txt`, written by hand.
const HEADER: &str = "site/llms-header.md";
/// The contract's schemas, and the list of its versions.
const SCHEMAS: &str = "crates/cli/schemas";

/// What `cargo xtask llms` was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Where it writes: Zola's output (`--public`), or `--full-only`'s
    /// `--out`.
    pub dir: PathBuf,
    /// `--full-only`: `llms-full.txt` alone, and no check that reads Zola's
    /// output.
    pub full_only: bool,
    /// The site's address, ending in `/`.
    pub base_url: String,
    /// The commit documented.
    pub commit: String,
    /// `--base`: what the branch is held against; none on `main` and for a
    /// release, where the full file's size only warns.
    pub base: Option<String>,
}

impl Options {
    /// `--public <dir> --base-url <url> --commit <sha>`, or `--full-only
    /// --out <dir>` with the same two, and `--base <ref>` with either;
    /// `None` for anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let (mut public, mut out, mut base_url, mut commit) = (None, None, None, None);
        let mut base = None;
        let mut full_only = false;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--full-only" => full_only = true,
                "--public" => public = Some(PathBuf::from(rest.next()?)),
                "--out" => out = Some(PathBuf::from(rest.next()?)),
                "--base-url" => base_url = Some(rest.next()?.clone()),
                "--commit" => commit = Some(rest.next()?.clone()),
                "--base" => base = Some(rest.next().filter(|rev| !rev.is_empty())?.clone()),
                _ => return None,
            }
        }
        let ((false, Some(dir), None) | (true, None, Some(dir))) = (full_only, public, out) else {
            return None;
        };
        let mut base_url: String = base_url.filter(|url| !url.is_empty())?;
        if !base_url.ends_with('/') {
            base_url.push('/');
        }
        let commit = commit.filter(|commit| !commit.is_empty())?;
        Some(Self {
            dir,
            full_only,
            base_url,
            commit,
            base,
        })
    }
}

/// What [`run`] reads besides the repository.
pub struct Env<'a> {
    /// The date of a commit, `YYYY-MM-DD` ([`git_date`]).
    pub date: &'a dyn Fn(&str) -> Result<String, String>,
    /// Learn as the branch's base has it ([`learn_at`]); none with no base.
    pub learn_before: Option<&'a Path>,
}

/// What [`run`] found: what fails it, and what it prints.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Every check that failed (empty means it passed).
    pub errors: Vec<String>,
    /// What doesn't fail it but should be seen on the PR: a topic's file
    /// near its cap.
    pub warnings: Vec<String>,
    /// What it says, on stdout: the files' sizes, the links it didn't
    /// check.
    pub notes: Vec<String>,
}

/// A commit's date, from `git log` in the checkout at `root`.
pub fn git_date(root: &Path) -> impl Fn(&str) -> Result<String, String> + '_ {
    move |commit| {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["log", "-1", "--format=%cs", commit, "--"])
            .output()
            .map_err(|e| format!("git log: {e}"))?;
        let date = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if output.status.success() && !date.is_empty() {
            Ok(date)
        } else {
            Err(format!(
                "git log -1 --format=%cs {commit}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    }
}

/// Writes the twins, `llms.txt`, the topics' files, `llms-full.txt` and the
/// schemas into
/// `options.dir` (or `llms-full.txt` alone, with `--full-only`) from the
/// checkout at `root`, and checks them.
pub fn run(root: &Path, options: &Options, env: &Env) -> Outcome {
    let mut out = Outcome::default();
    let facts = match facts(root, options, env) {
        Ok(facts) => facts,
        Err(e) => {
            out.errors.push(e);
            return out;
        }
    };
    out.errors.extend(check_membership(root));
    let (pages, errors) = read_pages(root);
    out.errors.extend(errors);
    let sections = sections(&pages);
    let listed = listed(&sections);
    if listed.is_empty() {
        out.errors.push(format!(
            "{CONTENT}/{LEARN}_index.md: no Learn section to list"
        ));
    }

    let twins = urls(&pages);
    let site = Site {
        base: &facts.base,
        twins: &twins,
    };
    let snippets = root.join(SNIPPETS);
    let mut texts = Vec::new();
    let before = out.errors.len();
    for page in &listed {
        let (mut text, errors) = twin(page, &site, &snippets, &[]);
        out.errors.extend(errors);
        if page.is_list() {
            text.push_str(&page_list(page, &listed, site.base));
        }
        out.errors
            .extend(left_shortcodes(&format!("/{}index.md", page.url), &text));
        texts.push(text);
    }

    let in_full = full_twins(&pages, &listed, &site, &snippets);
    let full = full_text(&facts, &in_full);
    // A twin's error is already named at its twin; the full file has only
    // its own start to add.
    if out.errors.len() == before {
        out.errors.extend(left_shortcodes("llms-full.txt", &full));
    }
    out.notes.push(format!(
        "llms-full.txt: {} bytes, about {} tokens, {} pages",
        full.len(),
        full.len() / 4,
        in_full.len()
    ));
    out.errors
        .extend(write(&options.dir.join("llms-full.txt"), &full));
    if !options.full_only {
        let written = Written {
            facts: &facts,
            sections: &sections,
            listed: &listed,
            texts: &texts,
            in_full: &in_full,
            full_bytes: full.len(),
        };
        write_site(root, &options.dir, &written, &mut out);
    }
    out
}

/// Holds `llms-full.txt`, as the checkout weighs it, to its budget less its
/// margin: past that a branch that grew it fails, and any other is warned
/// ([`text_budget::hold`]).
fn hold_full(now: &Weight, facts: &Facts, env: &Env) -> Verdict {
    let place = "FULL_BUDGET_BYTES in crates/xtask/src/llms.rs";
    let size = now.size;
    let (shown, budget) = (thousands(size as u64), thousands(env.budget as u64));
    let cap = env.budget.saturating_sub(env.margin) as u64;
    let before = env.learn_before.map(|root| Weight::at(root, facts));
    let text = Text {
        size: size as u64,
        cap,
        unit: "bytes",
        over: if size > env.budget {
            format!("llms-full.txt is {shown} bytes, over its budget of {budget} ({place})")
        } else {
            format!(
                "llms-full.txt is {shown} bytes, {} under its budget of {budget} ({place}), less \
                 than its margin of {}",
                thousands((env.budget - size) as u64),
                thousands(env.margin as u64)
            )
        },
        fix: format!(
            "Shorten Learn{}, or raise the budget in a PR that says why.",
            before.as_ref().map_or_default(|before| now.grown(before))
        ),
    };
    text_budget::hold(&text, || match &before {
        Some(before) => Was::At {
            size: before.size as u64,
            cap: Some(cap),
        },
        None => Was::NoBase,
    })
}

/// The folders of `pages` that `llms-full.txt` leaves out: the book's
/// projects and the how-to pages.
fn left_out_folders(pages: &[Page]) -> Vec<&str> {
    pages
        .iter()
        .filter(|page| page.is_section && matches!(page.kind, Kind::Project | Kind::Skills))
        .map(|page| page.folder.as_str())
        .collect()
}

/// Whether `page` goes in `llms-full.txt`: not when it is in one of the
/// `projects`' folders (its landing page too), nor when it is written whole
/// for a newcomer an agent isn't ([`NOT_FOR_AGENTS`]).
fn for_agents(page: &Page, projects: &[&str]) -> bool {
    let in_project = projects
        .iter()
        .any(|folder| page.folder.starts_with(folder));
    let for_newcomer = page
        .newcomer
        .as_deref()
        .is_some_and(|to| NOT_FOR_AGENTS.contains(&to));
    !in_project && !for_newcomer
}

/// The twins `llms-full.txt` holds, each after its page's file, in
/// `listed`'s order: each page's for
/// an agent ([`for_agents`]), without the passages for newcomers, and a
/// lookup section's own page with the list of its pages in place of them
/// ([`lookup_list`]). A twin's errors are named once, at its twin: these
/// copies only leave the passages out.
fn full_twins<'a>(
    pages: &[Page],
    listed: &[&'a Page],
    site: &Site,
    snippets: &Path,
) -> Vec<(&'a Page, String)> {
    let projects = left_out_folders(pages);
    let lookups: Vec<&str> = pages
        .iter()
        .filter(|page| page.is_section && page.kind == Kind::Lookup)
        .map(|page| page.folder.as_str())
        .collect();
    listed
        .iter()
        .filter(|page| for_agents(page, &projects) && !looked_up(page, &lookups))
        .map(|page| {
            let mut text = twin(page, site, snippets, &NOT_FOR_AGENTS).0;
            if page.is_section && page.kind == Kind::Lookup {
                text.push_str(&lookup_list(page, listed, site.base));
            }
            (*page, text)
        })
        .collect()
}

/// Whether `page` is one of a `lookups` section's pages, which
/// `llms-full.txt` lists by its section ([`lookup_list`]) rather than
/// holds. The section's own page is not.
fn looked_up(page: &Page, lookups: &[&str]) -> bool {
    !page.is_section && lookups.contains(&page.folder.as_str())
}

/// What `llms-full.txt` adds under a section with `extra.lookup`, whose
/// pages are each read by name (the problem codes, which `cargo shuyi
/// explain` prints one at a time, ticket 2876): a line for each of its
/// pages in `listed`, its title linked to its twin at `base`.
fn lookup_list(section: &Page, listed: &[&Page], base: &str) -> String {
    let mut out = String::from(
        "\nThis file lists this section's pages rather than holding them, as each is read on its \
         own, by name:\n\n",
    );
    for page in listed.iter().filter(|page| page.is_under(section)) {
        let _ = writeln!(out, "- [{}]({base}{}index.md)", page.title, page.url);
    }
    out
}

/// What the twin of a section whose pages are read one at a time
/// ([`Page::is_list`]) ends with: a line for each of its pages in `listed`,
/// with its description. `llms.txt` has one line for them all.
fn page_list(section: &Page, listed: &[&Page], base: &str) -> String {
    let mut out = String::from("\n## Its pages\n\n");
    for page in listed.iter().filter(|page| page.is_under(section)) {
        out.push_str(&page_line(page, base));
    }
    out
}

/// A page's line in a list: its title linked to its twin at `base`, and its
/// description.
fn page_line(page: &Page, base: &str) -> String {
    let mut line = format!("- [{}]({base}{}index.md)", page.title, page.url);
    if let Some(description) = &page.description {
        let _ = write!(line, ": {description}");
    }
    line.push('\n');
    line
}

/// What [`run`] made, for [`write_site`].
struct Written<'a> {
    facts: &'a Facts,
    sections: &'a [(&'a Page, Vec<&'a Page>)],
    /// The pages in `llms.txt`'s order, with their twins' texts.
    listed: &'a [&'a Page],
    texts: &'a [String],
    /// What `llms-full.txt` holds, by page.
    in_full: &'a [(&'a Page, String)],
    full_bytes: usize,
}

/// Writes the twins, the schemas, the topics' files and `llms.txt` into
/// Zola's output, `public`, and checks them against it.
fn write_site(root: &Path, public: &Path, written: &Written, out: &mut Outcome) {
    let (listed, texts, facts) = (written.listed, written.texts, written.facts);
    for (page, text) in listed.iter().zip(texts) {
        let html = public.join(&page.url).join("index.html");
        if !html.is_file() {
            out.errors.push(format!(
                "{}:1: Zola built no /{}index.html, the URL the twins' rule gives it: the rule in \
                 crates/xtask/src/llms.rs and Zola's disagree",
                page.file(),
                page.url
            ));
        }
        out.errors
            .extend(write(&public.join(&page.url).join("index.md"), text));
    }
    let schemas = match copy_schemas(root, public, facts) {
        Ok(version) => version,
        Err(errors) => {
            out.errors.extend(errors);
            0
        }
    };
    let crates = match api_crates(root) {
        Ok(crates) => crates,
        Err(errors) => {
            out.errors.extend(errors);
            Vec::new()
        }
    };
    let header = match fs::read_to_string(root.join(HEADER)) {
        Ok(text) => {
            // Its install lines, on this build's base (ticket 3562).
            let text = text.replace("\r\n", "\n");
            let (text, errors) = expand_at(HEADER, &text, 1, &root.join(SNIPPETS), &facts.base);
            out.errors.extend(errors);
            text
        }
        Err(e) => {
            out.errors.push(format!("{HEADER}: {e}"));
            String::new()
        }
    };
    let (cap, topics) = topics(root, written, out);
    let llms = llms_txt(&Listing {
        header: &header,
        facts,
        cap,
        topics: &topics,
        sections: written.sections,
        in_full: written.in_full,
        full_bytes: written.full_bytes,
        schemas,
        released: &released(public),
    });
    out.notes.push(format!("llms.txt: {} bytes", llms.len()));
    out.errors.extend(over_index_budget(llms.len()));
    // The files an agent finds the rest by, whose links are checked: the
    // twins of the sections it lists are written above.
    let mut files = vec![
        ("llms.txt".to_owned(), llms),
        (
            format!("{}{}.md", parts::DIR, parts::API),
            api_md(facts, &crates),
        ),
    ];
    files.extend(topics.into_iter().map(|part| (part.file(), part.text)));
    for (name, text) in &files {
        out.errors.extend(write(&public.join(name), text));
    }
    let lists = listed.iter().zip(texts).filter(|(page, _)| page.is_list());
    files.extend(lists.map(|(page, text)| (format!("{}index.md", page.url), text.clone())));
    // pages.yml puts cargo doc's in api/, and the change feed in changes/
    // (ticket 3455).
    let unbuilt: Vec<&str> = ["api/", "changes/"]
        .into_iter()
        .filter(|dir| !public.join(dir).is_dir())
        .collect();
    for dir in &unbuilt {
        let held = if *dir == "api/" {
            ", only held to site/data/api.toml's crates"
        } else {
            ""
        };
        out.notes.push(format!(
            "llms: the links into {dir} weren't checked{held}, since {} has no {dir} (pages.yml writes it)",
            public.display()
        ));
    }
    let libs: Vec<&str> = crates.iter().map(|krate| krate.lib.as_str()).collect();
    let unbuilt = Unbuilt {
        dirs: &unbuilt,
        api_libs: &libs,
    };
    for (name, text) in &files {
        out.errors
            .extend(check_links(name, text, facts, root, public, &unbuilt));
    }
}

/// The topics' files of `root`'s `site/data/doc-parts.toml` and their cap,
/// with their errors, warnings and sizes in `out`.
fn topics(root: &Path, written: &Written, out: &mut Outcome) -> (usize, Vec<Part>) {
    let topics = match parts::read(root) {
        Ok(topics) => topics,
        Err(e) => {
            out.errors.push(e);
            return (0, Vec::new());
        }
    };
    let held: Vec<Held> = written
        .in_full
        .iter()
        .filter(|(page, _)| !page.is_list())
        .map(|(page, text)| Held {
            source: page.source.strip_prefix(LEARN).unwrap_or(&page.source),
            title: &page.title,
            twin: format!("{}{}index.md", written.facts.base, page.url),
            text,
        })
        .collect();
    let (cut, errors) = parts::cut(&topics, &held);
    out.errors.extend(errors);
    let (errors, warnings) = parts::hold(&cut, topics.cap);
    out.errors.extend(errors);
    out.warnings.extend(warnings);
    for part in &cut {
        out.notes
            .push(format!("{}: {} bytes", part.file(), part.text.len()));
    }
    (topics.cap, cut)
}

/// The error of an `llms.txt` of `bytes`, over [`INDEX_BUDGET_BYTES`].
fn over_index_budget(bytes: usize) -> Option<String> {
    (bytes > INDEX_BUDGET_BYTES).then(|| {
        format!(
            "llms.txt is {} bytes, over its budget of {} (INDEX_BUDGET_BYTES in \
             crates/xtask/src/llms.rs): shorten site/llms-header.md, or the parts' `answers` in {}",
            thousands(bytes as u64),
            thousands(INDEX_BUDGET_BYTES as u64),
            parts::FILE
        )
    })
}

/// What `llms.txt` and `llms-full.txt` say they document.
struct Facts {
    /// `[workspace.package] version` in the root `Cargo.toml`.
    version: String,
    commit: String,
    /// The commit's date, `YYYY-MM-DD`.
    date: String,
    /// The site's address, ending in `/`.
    base: String,
}

fn facts(root: &Path, options: &Options, env: &Env) -> Result<Facts, String> {
    let manifest = read_toml(&root.join("Cargo.toml"), "Cargo.toml")?;
    let version = manifest
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or("Cargo.toml: no `version` in `[workspace.package]`")?;
    Ok(Facts {
        version: version.to_owned(),
        commit: options.commit.clone(),
        date: (env.date)(&options.commit)?,
        base: options.base_url.clone(),
    })
}

fn read_toml(path: &Path, shown: &str) -> Result<toml::Table, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{shown}: {e}"))?;
    text.parse::<toml::Table>()
        .map_err(|e| format!("{shown}: {e}"))
}

/// Writes `text` to `path`, making its folders; the error, if any.
fn write(path: &Path, text: &str) -> Option<String> {
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, text));
    written.err().map(|e| format!("{}: {e}", path.display()))
}

// -- the pages --

/// A page of Learn that isn't a draft.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Page {
    /// From `site/content/`, `/`-separated (`learn/book/quick-start.md`).
    source: String,
    /// Its URL from the site's base (`learn/book/quick-start/`).
    url: String,
    /// Whether it is a section's `_index.md`.
    is_section: bool,
    /// A section's own folder, or the folder of the section a page is
    /// listed in (`learn/book/`).
    folder: String,
    /// A section's: the folder of the section above it; none for Learn.
    parent: Option<String>,
    title: String,
    description: Option<String>,
    weight: i64,
    /// A section's kind, from its `extra`.
    kind: Kind,
    /// `extra.newcomer`: the newcomer the whole page is written for.
    newcomer: Option<String>,
    /// `extra.step`: it is a step of one of the book's projects.
    step: bool,
    /// `extra.rust`: the Rust files its playground edits in the book's
    /// Codespace (ticket 2841), from its step's folder.
    rust: Vec<String>,
    /// The text after the front matter.
    body: String,
    /// The number of the body's first line in the file.
    body_line: usize,
}

impl Page {
    /// Its file, from the repository's root.
    fn file(&self) -> String {
        format!("{CONTENT}/{}", self.source)
    }

    /// Whether it is a section whose pages are each read on their own, so
    /// in no topic: a project, the guides, the how-to pages, the problem
    /// codes.
    fn is_list(&self) -> bool {
        self.is_section && self.kind != Kind::Plain
    }

    /// Whether it is one of `section`'s own pages.
    fn is_under(&self, section: &Page) -> bool {
        !self.is_section && self.folder == section.folder
    }
}

/// Each page's URL by its source, for the links between them.
fn urls(pages: &[Page]) -> BTreeMap<String, String> {
    pages
        .iter()
        .map(|page| (page.source.clone(), page.url.clone()))
        .collect()
}

/// The pages of `sections` in `llms.txt`'s order, each section's own first.
fn listed<'a>(sections: &[(&'a Page, Vec<&'a Page>)]) -> Vec<&'a Page> {
    sections
        .iter()
        .flat_map(|(section, pages)| std::iter::once(*section).chain(pages.iter().copied()))
        .collect()
}

/// Every page of Learn but the drafts, and every error reading them.
fn read_pages(root: &Path) -> (Vec<Page>, Vec<String>) {
    let content = root.join(CONTENT);
    let mut files = Vec::new();
    let mut errors = Vec::new();
    if let Err(e) = markdown_under(&content.join(LEARN), &mut files) {
        errors.push(format!("{CONTENT}/{LEARN}: {e}"));
    }
    files.sort();
    let mut pages = Vec::new();
    for file in files {
        let source = file
            .strip_prefix(&content)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        let shown = format!("{CONTENT}/{source}");
        let text = match fs::read_to_string(&file) {
            Ok(text) => text.replace("\r\n", "\n"),
            Err(e) => {
                errors.push(format!("{shown}: {e}"));
                continue;
            }
        };
        match page(&source, &shown, &text) {
            Ok(Some(page)) => pages.push(page),
            Ok(None) => {}
            Err(e) => errors.push(e),
        }
    }
    let sections: BTreeSet<String> = pages
        .iter()
        .filter(|page| page.is_section)
        .map(|page| page.folder.clone())
        .collect();
    for page in &mut pages {
        if page.is_section {
            page.parent = parent_folder(&page.folder).and_then(|up| nearest(&sections, up));
        } else if let Some(folder) = nearest(&sections, &page.folder) {
            page.folder = folder;
        } else {
            errors.push(format!(
                "{}: no section holds it: no folder above it has an `_index.md`",
                page.file()
            ));
        }
    }
    (pages, errors)
}

fn markdown_under(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            markdown_under(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
    Ok(())
}

/// The page in the file `source` (shown as `shown`) holding `text`; none
/// for a draft. Its `folder` is the folder it is in, until [`read_pages`]
/// finds its section.
fn page(source: &str, shown: &str, text: &str) -> Result<Option<Page>, String> {
    let front = front_matter(shown, text)?;
    if front.draft {
        return Ok(None);
    }
    let url = url_of(source).map_err(|e| format!("{shown}: {e}"))?;
    let name = source.rsplit('/').next().unwrap_or(source);
    let is_section = name == "_index.md";
    let folder = if is_section {
        url.clone()
    } else if name == "index.md" {
        parent_folder(&url).unwrap_or_default().to_owned()
    } else {
        source[..source.len() - name.len()].to_owned()
    };
    Ok(Some(Page {
        source: source.to_owned(),
        url,
        is_section,
        folder,
        parent: None,
        title: front.title,
        description: front.description,
        weight: front.weight,
        kind: front.kind,
        newcomer: front.newcomer,
        step: front.step,
        rust: front.rust,
        body: text[front.body..].to_owned(),
        body_line: front.body_line,
    }))
}

/// The folder above `folder` (`learn/` above `learn/book/`); none above
/// the top.
fn parent_folder(folder: &str) -> Option<&str> {
    let trimmed = folder.strip_suffix('/')?;
    trimmed.rfind('/').map(|at| &trimmed[..=at])
}

/// The nearest of `sections` that is `folder` or above it.
fn nearest(sections: &BTreeSet<String>, mut folder: &str) -> Option<String> {
    loop {
        if sections.contains(folder) {
            return Some(folder.to_owned());
        }
        folder = parent_folder(folder)?;
    }
}

/// What a section is, as its `_index.md`'s `extra` says; a page's is
/// [`Kind::Plain`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A section of the book or of Learn.
    Plain,
    /// `extra.project = true`: one of the book's projects, left out of
    /// `llms-full.txt` ([`NOT_FOR_AGENTS`]).
    Project,
    /// `extra.lookup = true`: its pages are each read on their own, by
    /// name, so `llms-full.txt` lists them ([`lookup_list`], ticket 2876).
    Lookup,
    /// `extra.skills = true`: the how-to pages, written from the skill
    /// pack (ticket 2843), left out of `llms-full.txt` ([`NOT_FOR_AGENTS`]).
    Skills,
}

/// What a page's front matter gives.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Front {
    title: String,
    description: Option<String>,
    weight: i64,
    draft: bool,
    /// `extra.project`, or else `extra.lookup`.
    kind: Kind,
    /// `extra.newcomer`.
    newcomer: Option<String>,
    /// Whether it has `extra.step`.
    step: bool,
    /// `extra.rust`, its Rust tabs.
    rust: Vec<String>,
    /// Where its body starts, in bytes.
    body: usize,
    /// Its body's first line's number.
    body_line: usize,
}

/// The TOML between the `+++` lines at the start of `text`, the file
/// `shown`.
fn front_matter(shown: &str, text: &str) -> Result<Front, String> {
    let mut lines = text.split_inclusive('\n');
    let first = lines.next().unwrap_or_default();
    if first.trim_end() != "+++" {
        return Err(format!(
            "{shown}:1: no front matter: a page of Learn starts with a `+++` line"
        ));
    }
    let mut at = first.len();
    let mut end = None;
    for (index, line) in lines.enumerate() {
        if line.trim_end() == "+++" {
            end = Some((at, at + line.len(), index + 3));
            break;
        }
        at += line.len();
    }
    let Some((toml_end, body, body_line)) = end else {
        return Err(format!(
            "{shown}:1: its front matter has no closing `+++` line"
        ));
    };
    let toml_text = &text[first.len()..toml_end];
    let table: toml::Table = toml_text
        .parse()
        .map_err(|e| format!("{shown}: its front matter isn't TOML: {e}"))?;
    for key in ["slug", "path"] {
        if table.contains_key(key) {
            let line = toml_text
                .lines()
                .position(|line| {
                    line.trim_start()
                        .strip_prefix(key)
                        .is_some_and(|rest| rest.trim_start().starts_with('='))
                })
                .map_or(1, |index| index + 2);
            return Err(format!(
                "{shown}:{line}: sets `{key}`, and the twins' URL rule follows only the file's name: \
                 drop it, or add its rule to crates/xtask/src/llms.rs"
            ));
        }
    }
    let title = table
        .get("title")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("{shown}:1: no `title` in its front matter"))?;
    let extra = table.get("extra").and_then(toml::Value::as_table);
    let flag = |key: &str| {
        extra
            .and_then(|extra| extra.get(key))
            .and_then(toml::Value::as_bool)
            .unwrap_or(false)
    };
    Ok(Front {
        title: title.to_owned(),
        description: table
            .get("description")
            .and_then(toml::Value::as_str)
            .map(str::to_owned),
        weight: table
            .get("weight")
            .and_then(toml::Value::as_integer)
            .unwrap_or(0),
        draft: table
            .get("draft")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false),
        kind: if flag("project") {
            Kind::Project
        } else if flag("skills") {
            Kind::Skills
        } else if flag("lookup") {
            Kind::Lookup
        } else {
            Kind::Plain
        },
        newcomer: extra
            .and_then(|extra| extra.get("newcomer"))
            .and_then(toml::Value::as_str)
            .map(str::to_owned),
        step: extra.is_some_and(|extra| extra.contains_key("step")),
        rust: extra
            .and_then(|extra| extra.get("rust"))
            .and_then(toml::Value::as_array)
            .map_or_default(|list| {
                list.iter()
                    .filter_map(toml::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            }),
        body,
        body_line,
    })
}

/// The URL of the page in `source` (from `site/content/`), Zola's rule for
/// names in slug form: `learn/book/x.md` is `learn/book/x/`, and an
/// `_index.md` or an `index.md` is its folder's.
fn url_of(source: &str) -> Result<String, String> {
    let stem = source
        .strip_suffix(".md")
        .ok_or_else(|| format!("`{source}` isn't a Markdown file"))?;
    let mut parts: Vec<&str> = stem.split('/').collect();
    if matches!(parts.last(), Some(&("_index" | "index"))) {
        parts.pop();
    }
    for part in &parts {
        let dated = part.len() > 10
            && part[..10].bytes().enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            });
        if part.is_empty()
            || dated
            || !part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(format!(
                "`{part}` isn't a name the twins' URL rule knows (lowercase ASCII letters, digits \
                 and `-`, and no date first): rename it, or add its rule to crates/xtask/src/llms.rs"
            ));
        }
    }
    let mut url = String::new();
    for part in parts {
        url.push_str(part);
        url.push('/');
    }
    Ok(url)
}

/// The sections in `llms.txt`'s order, each with its pages: Learn first,
/// then each section's sections after it, in `weight` order and then by
/// file name, as are the pages.
fn sections(pages: &[Page]) -> Vec<(&Page, Vec<&Page>)> {
    fn visit<'a>(section: &'a Page, pages: &'a [Page], out: &mut Vec<(&'a Page, Vec<&'a Page>)>) {
        let key = |page: &&Page| (page.weight, page.source.clone());
        let mut listed: Vec<&Page> = pages
            .iter()
            .filter(|page| !page.is_section && page.folder == section.folder)
            .collect();
        listed.sort_by_key(key);
        out.push((section, listed));
        let mut below: Vec<&Page> = pages
            .iter()
            .filter(|page| page.is_section && page.parent.as_deref() == Some(&section.folder))
            .collect();
        below.sort_by_key(key);
        for section in below {
            visit(section, pages, out);
        }
    }
    let mut out = Vec::new();
    if let Some(top) = pages
        .iter()
        .find(|page| page.is_section && page.folder == LEARN)
    {
        visit(top, pages, &mut out);
    }
    out
}

// -- the twins --

/// Where the twins are: the site's base, and each twin's URL by its page's
/// file (`learn/book/x.md`).
struct Site<'a> {
    base: &'a str,
    twins: &'a BTreeMap<String, String>,
}

/// The twin of `page` without the passages marked for the newcomers
/// `leave_out`, nor its tables' rows marked for them in a `New to` column
/// ([`new_to`]), and every error making it. A page marked whole has its
/// label under its `Source:` line, and each passage left in is a
/// blockquote under its label and topic (ADR-0090 §5).
fn twin(page: &Page, site: &Site, snippets: &Path, leave_out: &[&str]) -> (String, Vec<String>) {
    let shown = page.file();
    let (parts, mut errors) = book::parts(&shown, &page.body, page.body_line);
    let mut expanded = String::with_capacity(page.body.len());
    for part in parts {
        if let Some(mark) = &part.mark
            && leave_out.contains(&mark.to.as_str())
        {
            continue;
        }
        let text = if let Some(check) = &part.check {
            checked(check)
        } else if let Some(exercise) = &part.exercise {
            exercised(exercise)
        } else {
            let (text, part_errors) = expand_at(&shown, part.text, part.line, snippets, site.base);
            errors.extend(part_errors);
            // A table's rows marked in its `New to` column, as a passage is
            // (ticket 2886), before a marked passage is quoted; the errors
            // come from the twin, whose `leave_out` is empty and which keeps
            // every row.
            let (text, row_errors) = new_to::without_rows_for(&shown, &text, leave_out);
            errors.extend(row_errors);
            text
        };
        let text = match &part.mark {
            Some(mark) => quoted(mark, &text),
            None => text,
        };
        // One blank line between parts, where a passage was left out too.
        if expanded.ends_with("\n\n") {
            expanded.push_str(text.trim_start_matches('\n'));
        } else {
            expanded.push_str(&text);
        }
    }
    let (linked, link_errors) = rewrite_links(&shown, &expanded, &page.url, site);
    errors.extend(link_errors);
    let whole = page
        .newcomer
        .as_deref()
        .and_then(book::label)
        .map_or_default(|label| format!("> **{label}** This whole page.\n\n"));
    let pad = if page.step {
        let file = page.source.rsplit('/').next().unwrap_or(&page.source);
        codespace(file.trim_end_matches(".md"), &page.rust)
    } else {
        String::new()
    };
    let text = format!(
        "# {}\n\nSource: {}{}\n\n{whole}{pad}{}\n",
        page.title,
        site.base,
        page.url,
        linked.trim()
    );
    (text, errors)
}

/// What a step's page says under **Play this step** of the book's
/// Codespace (`templates/chapter.html`), for the step whose folder is
/// `step`, and the Rust files its playground edits there (`rust`, from its
/// folder; ticket 2841).
fn codespace(step: &str, rust: &[String]) -> String {
    let mut text = format!(
        "Open this book in a Codespace: <{CODESPACE}>. A Codespace is a computer in your browser, \
         with Rust and the book's project ready, paid from your own GitHub account's free hours. \
         It opens this book beside an editor of the project, and there **Play this step** and the \
         playground play your own build of this step, the folder `{step}/`, built again each time \
         you save a change to its files. Its Rust is in `{step}/crates/game/src/`. A Codespace that \
         has just opened may still be building the other steps for a few minutes.\n\n"
    );
    if !rust.is_empty() {
        let files: Vec<String> = rust.iter().map(|path| format!("`{step}/{path}`")).collect();
        let _ = write!(
            text,
            "In the Codespace, this step's playground edits its Rust too, a tab for each of {}: \
             **Run** saves your change to the file, and the game is built again and plays it.\n\n",
            files.join(", ")
        );
    }
    text
}

/// A quick check as text (ticket 2827): its question, then each answer,
/// right or wrong, and why.
fn checked(check: &book::Check) -> String {
    let mut out = format!("\n**Quick check.** {}\n\n", check.question);
    for answer in &check.answers {
        let verdict = if answer.right { "Right" } else { "Wrong" };
        let _ = writeln!(out, "- {verdict}: {} — {}", answer.text, answer.why);
    }
    out.push('\n');
    out
}

/// An exercise as text (ticket 2828): its task, where it is done and
/// checked, and its hint.
fn exercised(exercise: &book::Exercise) -> String {
    format!(
        "\n**Exercise.** {}\n\nDo it in this step's playground, in `files/{}`: **Check my work** \
         there runs the game on your files, and says whether the exercise is done, and why.\n\n\
         Hint: {}\n\n",
        exercise.task, exercise.file, exercise.hint
    )
}

/// A marked passage's `text` as a blockquote: its label and topic, then
/// each of its lines.
fn quoted(mark: &book::Mark, text: &str) -> String {
    let label = book::label(&mark.to).unwrap_or(&mark.to);
    let mut out = format!("> **{label}** {}\n>\n", mark.topic);
    for line in text.trim_matches('\n').lines() {
        if line.trim().is_empty() {
            out.push_str(">\n");
        } else {
            let _ = writeln!(out, "> {line}");
        }
    }
    out
}

/// [`expand_at`] on the site at the install lines' own address.
#[cfg(test)]
fn expand(shown: &str, body: &str, first_line: usize, snippets: &Path) -> (String, Vec<String>) {
    expand_at(
        shown,
        body,
        first_line,
        snippets,
        crate::install_lines::SITE,
    )
}

/// `body`, the text of `shown` from its line `first_line`, with Zola's
/// shortcodes expanded, as Zola reads them: before the Markdown, so in code
/// too. `snippet` becomes its code, and `install_line` the install script's
/// one-liner on the site at `base`; the escaped form, `{{/*` … `*/}}`,
/// becomes plain `{{` … `}}`; any other is an error.
fn expand_at(
    shown: &str,
    body: &str,
    first_line: usize,
    snippets: &Path,
    base: &str,
) -> (String, Vec<String>) {
    let mut out = String::with_capacity(body.len());
    let mut errors = Vec::new();
    let mut at = 0;
    while let Some(found) = body.as_bytes()[at..]
        .windows(2)
        .position(|pair| pair[0] == b'{' && matches!(pair[1], b'{' | b'%'))
    {
        let open = at + found;
        let opener = &body[open..open + 2];
        let closer = if opener == "{{" { "}}" } else { "%}" };
        out.push_str(&body[at..open]);
        let line = first_line + body[..open].matches('\n').count();
        let after = &body[open + 2..];
        if let Some(inner) = after.strip_prefix("/*")
            && let Some(end) = inner.find(&format!("*/{closer}"))
        {
            out.push_str(opener);
            out.push_str(&inner[..end]);
            out.push_str(closer);
            at = open + 2 + 2 + end + 2 + closer.len();
            continue;
        }
        match call(after, closer) {
            None => {
                out.push_str(opener);
                at = open + 2;
            }
            Some(Err(e)) => {
                errors.push(format!("{shown}:{line}: {e}"));
                out.push_str(opener);
                at = open + 2;
            }
            Some(Ok(call)) => {
                at = open + 2 + call.len;
                if opener == "{{"
                    && matches!(
                        call.name,
                        "snippet" | "try_it" | "shot" | "engine_terms" | "install_line"
                    )
                {
                    let expanded = match call.name {
                        "snippet" => snippet(call.args, snippets),
                        "install_line" => install_line(call.args, base),
                        "try_it" => try_it(call.args, snippets),
                        "engine_terms" => engine_terms(call.args, snippets),
                        _ => shot(call.args, snippets),
                    };
                    match expanded {
                        Ok(code) => out.push_str(&code),
                        Err(e) => errors.push(format!("{shown}:{line}: {e}")),
                    }
                } else {
                    errors.push(format!(
                        "{shown}:{line}: the shortcode `{}` has no expansion in the twins: add one to \
                         crates/xtask/src/llms.rs",
                        call.name
                    ));
                }
            }
        }
    }
    out.push_str(&body[at..]);
    (out, errors)
}

/// A shortcode's call: `name(args)` and its closer.
pub struct Call<'a> {
    pub name: &'a str,
    pub args: &'a str,
    /// Its length in bytes after the opener, the closer included.
    pub len: usize,
}

/// The call after a `{{` or `{%`: none when it isn't one (Zola leaves that
/// text as it is), an error when it starts as one and doesn't end.
pub fn call<'a>(after: &'a str, closer: &str) -> Option<Result<Call<'a>, String>> {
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
    let Some(close) = close else {
        return Some(Err(format!("the shortcode `{name}` has no closing `)`")));
    };
    let tail = rest[close + 1..].trim_start();
    if !tail.starts_with(closer) {
        return Some(Err(format!(
            "the shortcode `{name}` doesn't end with `{closer}`"
        )));
    }
    Some(Ok(Call {
        name,
        args: &rest[1..close],
        len: after.len() - tail.len() + closer.len(),
    }))
}

/// A shortcode's arguments, `name=value` split by commas, a value quoted
/// with `"`, `'` or `` ` `` or bare.
pub fn arguments(args: &str) -> Result<Vec<(&str, &str)>, String> {
    let mut out = Vec::new();
    let mut rest = args.trim();
    while !rest.is_empty() {
        let eq = rest
            .find('=')
            .ok_or_else(|| format!("`{rest}` isn't `name=value`"))?;
        let key = rest[..eq].trim();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("`{key}` isn't an argument's name"));
        }
        let value = rest[eq + 1..].trim_start();
        let (value, after) = if let Some(q @ ('"' | '\'' | '`')) = value.chars().next() {
            let end = value[1..]
                .find(q)
                .ok_or_else(|| format!("the value of `{key}` has no closing {q}"))?;
            (&value[1..=end], &value[end + 2..])
        } else {
            let end = value.find(',').unwrap_or(value.len());
            (value[..end].trim(), &value[end..])
        };
        out.push((key, value));
        let after = after.trim_start();
        rest = match after.strip_prefix(',') {
            Some(next) => next.trim_start(),
            None if after.is_empty() => after,
            None => return Err(format!("no `,` after the value of `{key}`")),
        };
    }
    Ok(out)
}

/// The `snippet` shortcode (`site/templates/shortcodes/snippet.md`): the
/// lines of `site/snippets/<file>`, or with `step` of
/// `site/tutorial/<step>/<file>`, between `// ANCHOR: <anchor>` and
/// `// ANCHOR_END: <anchor>` (with no `anchor`, of the whole file), other
/// anchors' lines left out, as a fenced block in `language` (`rust` unless
/// given).
fn snippet(args: &str, snippets: &Path) -> Result<String, String> {
    let (mut file, mut anchor, mut language, mut step) = (None, None, "rust", None);
    for (key, value) in arguments(args).map_err(|e| format!("snippet: {e}"))? {
        match key {
            "file" => file = Some(value),
            "anchor" => anchor = Some(value),
            "language" => language = value,
            "step" => step = Some(value),
            _ => {
                return Err(format!(
                    "snippet: no argument `{key}` (it takes `file`, `anchor`, `language` and `step`)"
                ));
            }
        }
    }
    let file = file.ok_or("snippet: no `file`")?;
    let (path, shown) = match step {
        Some(step) => (
            snippets.with_file_name("tutorial").join(step).join(file),
            format!("site/tutorial/{step}/{file}"),
        ),
        None => (snippets.join(file), format!("{SNIPPETS}/{file}")),
    };
    let source = fs::read_to_string(path).map_err(|e| format!("snippet: {shown}: {e}"))?;
    let lines = match anchor {
        Some(anchor) => anchored(&source, anchor).ok_or_else(|| {
            format!("snippet: no `// ANCHOR: {anchor}` … `// ANCHOR_END: {anchor}` in {shown}")
        })?,
        None => whole(&source),
    };
    Ok(format!("```{language}\n{}\n```", lines.join("\n")))
}

/// The `engine_terms` shortcode (`site/templates/shortcodes/engine_terms.md`,
/// ticket 3413): appendix A's table, from `site/data/engine-terms.toml`
/// beside `site/snippets`. It takes no argument.
/// The `install_line` shortcode's code block on the site at `base`:
/// `shell="sh"`, or `shell="powershell"` (ticket 3562), as its template
/// (`site/templates/shortcodes/install_line.md`) writes it.
fn install_line(args: &str, base: &str) -> Result<String, String> {
    match args.split_whitespace().collect::<String>().as_str() {
        "shell=\"sh\"" => Ok(format!(
            "```bash\n{}\n```",
            crate::install_lines::sh_at(base)
        )),
        "shell=\"powershell\"" => Ok(format!(
            "```powershell\n{}\n```",
            crate::install_lines::ps_at(base)
        )),
        _ => Err(format!(
            "install_line: it takes `shell=\"sh\"` or `shell=\"powershell\"`, and was given `{args}`"
        )),
    }
}

fn engine_terms(args: &str, snippets: &Path) -> Result<String, String> {
    if !args.trim().is_empty() {
        return Err(format!(
            "engine_terms: it takes no argument, and was given `{args}`"
        ));
    }
    let path = snippets.with_file_name("data").join("engine-terms.toml");
    let text =
        fs::read_to_string(&path).map_err(|e| format!("engine_terms: {}: {e}", api_text::TERMS))?;
    Ok(api_text::table(&api_text::read_terms(&text)?)
        .trim_end()
        .to_owned())
}

/// The `try_it` shortcode (`site/templates/shortcodes/try_it.md`, ticket
/// 2818): the try `name` of `site/tutorial/tries.toml`, each edit as a diff
/// and each picture as an image, from `site/static/tutorial-tries/<name>/`,
/// which must be there; a try of the Rust code ends with [`TRY_RUST`].
fn try_it(args: &str, snippets: &Path) -> Result<String, String> {
    let mut name = None;
    for (key, value) in arguments(args).map_err(|e| format!("try_it: {e}"))? {
        match key {
            "name" => name = Some(value),
            _ => return Err(format!("try_it: no argument `{key}` (it takes `name`)")),
        }
    }
    let name = name.ok_or("try_it: no `name`")?;
    let site = snippets.parent().unwrap_or(snippets);
    let list = fs::read_to_string(site.join("tutorial/tries.toml"))
        .map_err(|e| format!("try_it: site/tutorial/tries.toml: {e}"))?;
    let tries = tries::parse(&list).map_err(|errors| format!("try_it: {}", errors.join("; ")))?;
    let one = tries
        .get(name)
        .ok_or_else(|| format!("try_it: site/tutorial/tries.toml has no try `{name}`"))?;
    let mut out = String::new();
    for edit in &one.edits {
        let _ = write!(out, "In `{}`:\n\n```diff\n", edit.file);
        for line in edit.find.lines() {
            let _ = writeln!(out, "- {line}");
        }
        for line in edit.replace.lines() {
            let _ = writeln!(out, "+ {line}");
        }
        out.push_str("```\n\n");
    }
    let alts = [Some(one.alt.as_str()), one.after.as_deref()];
    for (file, alt) in tries::pictures(one).iter().zip(alts.into_iter().flatten()) {
        let path = format!("tutorial-tries/{name}/{file}");
        if no_picture(site, &path) {
            return Err(format!(
                "try_it: site/static/{path} isn't there: run `cargo xtask tutorial-tries {name}`"
            ));
        }
        let _ = write!(out, "![{alt}](/{path})\n\n");
    }
    let rust = |file: &str| Path::new(file).extension().is_some_and(|e| e == "rs");
    if one.edits.iter().any(|edit| rust(&edit.file)) {
        out.push_str(TRY_RUST);
    }
    Ok(out.trim_end().to_owned())
}

/// Whether the site's folder `site` lacks the picture `path` its build would
/// serve. The base's copy of Learn holds no `static/` at all ([`learn_at`]),
/// and its pictures were checked before it merged.
fn no_picture(site: &Path, path: &str) -> bool {
    let pictures = site.join("static");
    pictures.is_dir() && !pictures.join(path).is_file()
}

/// The `shot` shortcode (`site/templates/shortcodes/shot.html`, ticket
/// 2813): shot `name` of `example` as an image with its `alt`, from
/// `site/static/shots/<example>/<name>.png`, which must be there (as the
/// build has it), and its `caption`, if any, a line in italics under it.
fn shot(args: &str, snippets: &Path) -> Result<String, String> {
    let (mut example, mut name, mut alt, mut caption) = (None, None, None, None);
    for (key, value) in arguments(args).map_err(|e| format!("shot: {e}"))? {
        match key {
            "example" => example = Some(value),
            "name" => name = Some(value),
            "alt" => alt = Some(value),
            "caption" => caption = Some(value),
            _ => {
                return Err(format!(
                    "shot: no argument `{key}` (it takes `example`, `name`, `alt` and `caption`)"
                ));
            }
        }
    }
    let example = example.ok_or("shot: no `example`")?;
    let name = name.ok_or("shot: no `name`")?;
    let alt = alt
        .filter(|alt| !alt.is_empty())
        .ok_or_else(|| format!("shot: `{example}/{name}` has no `alt`"))?;
    let path = format!("shots/{example}/{name}.png");
    let site = snippets.parent().unwrap_or(snippets);
    if no_picture(site, &path) {
        return Err(format!(
            "shot: site/static/{path} isn't there: run `bash site/copy-shots.sh`, and `cargo shuyi \
             frame-png --shot {name}` in examples/{example}/ if it has no shots/{name}.png"
        ));
    }
    let mut out = format!("![{alt}](/{path})");
    if let Some(caption) = caption.filter(|caption| !caption.is_empty()) {
        let _ = write!(out, "\n\n*{caption}*");
    }
    Ok(out)
}

/// What a try of the Rust code says under its pictures, as the shortcode
/// says it (ticket 2820): a page can try only the data files.
const TRY_RUST: &str = "This change is to the Rust code: try it on your own machine, where \
    `cargo run` builds the game again with it. A web page can't build Rust.";

/// Every line of `source`, without the anchors' lines, as the shortcode
/// shows a file named with no anchor. The empty line after its last
/// newline stays, as the shortcode's split keeps it.
fn whole(source: &str) -> Vec<&str> {
    source
        .split('\n')
        .map(|raw| raw.trim_end_matches('\r'))
        .filter(|line| {
            let bare = line.trim();
            !bare.starts_with("// ANCHOR: ") && !bare.starts_with("// ANCHOR_END: ")
        })
        .collect()
}

/// The lines of `source` inside its first `anchor`, without the lines of
/// other anchors; none when it has no such anchor, or it doesn't end.
pub fn anchored<'a>(source: &'a str, anchor: &str) -> Option<Vec<&'a str>> {
    let begin = format!("// ANCHOR: {anchor}");
    let end = format!("// ANCHOR_END: {anchor}");
    let mut lines = Vec::new();
    let mut inside = false;
    for raw in source.split('\n') {
        let line = raw.trim_end_matches('\r');
        let bare = line.trim();
        if inside {
            if bare == end {
                return Some(lines);
            }
            if !bare.starts_with("// ANCHOR: ") && !bare.starts_with("// ANCHOR_END: ") {
                lines.push(line);
            }
        } else if bare == begin {
            inside = true;
        }
    }
    None
}

/// The Markdown extensions Zola turns on that change where links are.
fn extensions() -> Extensions {
    Extensions::ENABLE_TABLES
        | Extensions::ENABLE_FOOTNOTES
        | Extensions::ENABLE_STRIKETHROUGH
        | Extensions::ENABLE_TASKLISTS
}

/// `text`, of the page at `page_url`, with each link's and image's target
/// made absolute: a Zola link (`@/…`) to a page with a twin goes to the
/// twin, any other to its HTML URL, and a relative one is read against the
/// page's URL. Only the targets' bytes change.
fn rewrite_links(shown: &str, text: &str, page_url: &str, site: &Site) -> (String, Vec<String>) {
    rewrite(shown, text, &|dest| absolute(dest, page_url, site))
}

/// `text`, of the file `shown`, with each link's and image's target as `to`
/// gives it; none leaves it as it is. Only the targets' bytes change.
fn rewrite(
    shown: &str,
    text: &str,
    to: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> (String, Vec<String>) {
    let parser = Parser::new_ext(text, extensions());
    let mut found: Vec<(Range<usize>, String, &str)> = parser
        .reference_definitions()
        .iter()
        .map(|(_, def)| (def.span.clone(), def.dest.to_string(), "]:"))
        .collect();
    for (event, range) in parser.into_offset_iter() {
        if let Event::Start(
            Tag::Link {
                link_type: LinkType::Inline,
                dest_url,
                ..
            }
            | Tag::Image {
                link_type: LinkType::Inline,
                dest_url,
                ..
            },
        ) = event
        {
            found.push((range, dest_url.to_string(), "]("));
        }
    }
    let mut changes = Vec::new();
    let mut errors = Vec::new();
    for (span, dest, marker) in found {
        match to(&dest) {
            Ok(None) => {}
            Ok(Some(url)) => match target_bytes(text, span, &dest, marker) {
                Some(bytes) => changes.push((bytes, url)),
                None => errors.push(format!(
                    "{shown}: the link to `{dest}` isn't written as its target: write it plainly"
                )),
            },
            Err(e) => errors.push(format!("{shown}: the link to `{dest}`: {e}")),
        }
    }
    changes.sort_by_key(|(bytes, _)| bytes.start);
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (bytes, url) in changes {
        if bytes.start < at {
            continue;
        }
        out.push_str(&text[at..bytes.start]);
        out.push_str(&url);
        at = bytes.end;
    }
    out.push_str(&text[at..]);
    (out, errors)
}

/// Where in `text[span]` the target `dest` is written: after the last
/// `marker` (`](` or `]:`) it follows, spaces and a `<` aside.
fn target_bytes(text: &str, span: Range<usize>, dest: &str, marker: &str) -> Option<Range<usize>> {
    let slice = &text[span.clone()];
    slice.rmatch_indices(marker).find_map(|(at, _)| {
        let after = &slice[at + marker.len()..];
        let mut start = at + marker.len() + (after.len() - after.trim_start().len());
        if slice[start..].starts_with('<') {
            start += 1;
        }
        slice[start..]
            .starts_with(dest)
            .then(|| span.start + start..span.start + start + dest.len())
    })
}

/// `dest`, a link of the page at `page_url`, as an absolute URL; none when
/// it stays as it is (a web link, an anchor).
fn absolute(dest: &str, page_url: &str, site: &Site) -> Result<Option<String>, String> {
    if dest.is_empty()
        || dest.starts_with('#')
        || dest.contains("://")
        || dest.starts_with("mailto:")
    {
        return Ok(None);
    }
    if let Some(internal) = dest.strip_prefix("@/") {
        let (path, anchor) = internal.split_at(internal.find('#').unwrap_or(internal.len()));
        let url = match site.twins.get(path) {
            Some(url) => format!("{url}index.md"),
            None => url_of(path)?,
        };
        return Ok(Some(format!("{}{url}{anchor}", site.base)));
    }
    if let Some(rooted) = dest.strip_prefix('/') {
        return Ok(Some(format!("{}{rooted}", site.base)));
    }
    Ok(Some(format!("{}{}", site.base, resolve(page_url, dest))))
}

/// The relative `dest` read against the URL `page_url` (both from the
/// site's base).
fn resolve(page_url: &str, dest: &str) -> String {
    let (path, suffix) = dest.split_at(dest.find(['#', '?']).unwrap_or(dest.len()));
    let mut parts: Vec<&str> = page_url
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    let mut out = parts.join("/");
    if path.ends_with('/') && !out.is_empty() {
        out.push('/');
    }
    out + suffix
}

/// A `{{` or `{%` left in `text`, the file `shown`, outside code: a
/// shortcode nothing expanded.
fn left_shortcodes(shown: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut code = 0_usize;
    for (event, range) in Parser::new_ext(text, extensions()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => code += 1,
            Event::End(TagEnd::CodeBlock) => code = code.saturating_sub(1),
            Event::Text(t) | Event::Html(t) | Event::InlineHtml(t)
                if code == 0 && (t.contains("{{") || t.contains("{%")) =>
            {
                let line = text[..range.start].matches('\n').count() + 1;
                errors.push(format!(
                    "{shown}:{line}: a `{{{{` or `{{%` outside code: a shortcode left unexpanded \
                     (crates/xtask/src/llms.rs), or text to put in code"
                ));
            }
            _ => {}
        }
    }
    errors
}

// -- the files --

/// `llms-full.txt`: a line on what it is, then each twin, split by `---`.
fn full_text(facts: &Facts, twins: &[(&Page, String)]) -> String {
    let mut out = format!(
        "# Shuyi Engine {}: every page of Learn\n\nFrom commit {} of {}. It is a file to \
         search, not to read whole: in a game, `cargo shuyi docs <words>` searches these pages at \
         the game's own engine, and {}llms.txt lists `main`'s by topic, each a small file. It leaves out the book's projects, which teach people \
         from nothing, and the pages and passages written for a newcomer to programming, to making \
         games or to Rust: an agent has the chapters, the API docs and the projects' sources. It \
         leaves out the how-to pages too, as an agent has the skill pack they are written from. It \
         keeps the passages for a newcomer to Shuyi, each a blockquote under \"New to Shuyi?\". \
         A section whose pages are each read on their own, by name, as the problem codes are \
         (`cargo shuyi explain <code>` prints one), keeps its own page here and lists its pages \
         under it, each title linked to its page.\n",
        facts.version, facts.commit, facts.date, facts.base
    );
    for (_, twin) in twins {
        out.push_str("\n---\n\n");
        out.push_str(twin);
    }
    out
}

/// An engine crate whose API docs are at `/api/<lib>/`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Crate {
    /// Rustdoc's folder name (`shuyi_core`).
    lib: String,
    description: String,
}

/// The crates of `site/data/api.toml`, the one list of the crates whose API
/// the site documents (ticket 3955), sorted by rustdoc's folder name: each
/// with the `description` of the package under `crates/` its row names
/// ([`api_text::row_package`]).
fn api_crates(root: &Path) -> Result<Vec<Crate>, Vec<String>> {
    let rows = api_text::site_rows(root).map_err(|e| vec![e])?;
    let packages = api_text::engine_packages(root)?;
    let mut crates = Vec::new();
    let mut errors = Vec::new();
    for row in &rows {
        match api_text::row_package(row, &packages) {
            Ok(package) => crates.push(Crate {
                lib: row.name.clone(),
                description: package.description.clone(),
            }),
            Err(e) => errors.push(e),
        }
    }
    crates.sort_by(|a, b| a.lib.cmp(&b.lib));
    if errors.is_empty() {
        Ok(crates)
    } else {
        Err(errors)
    }
}

/// What [`api_text::check_rows`] finds between `site/data/api.toml` and the
/// packages under `crates/` at `root`: the membership check, held here, in a
/// command CI's `site` job runs on every PR (ticket 3955).
fn check_membership(root: &Path) -> Vec<String> {
    let rows = match api_text::site_rows(root) {
        Ok(rows) => rows,
        Err(e) => return vec![e],
    };
    match api_text::engine_packages(root) {
        Ok(packages) => api_text::check_rows(&rows, &packages),
        Err(errors) => errors,
    }
}

/// The released versions whose frozen copy is in `public`
/// (`v<x.y>/llms-full.txt`), newest first, as `x.y`.
fn released(public: &Path) -> Vec<String> {
    let mut found: Vec<(u64, u64)> = fs::read_dir(public)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join("llms-full.txt").is_file())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let (major, minor) = name.strip_prefix('v')?.split_once('.')?;
            Some((major.parse().ok()?, minor.parse().ok()?))
        })
        .collect();
    found.sort_unstable_by(|a, b| b.cmp(a));
    found
        .into_iter()
        .map(|(major, minor)| format!("{major}.{minor}"))
        .collect()
}

/// Copies the schemas to `public/contract/schemas/v<N>/` with an index;
/// N, the contract's last version.
fn copy_schemas(root: &Path, public: &Path, facts: &Facts) -> Result<u64, Vec<String>> {
    let schemas = root.join(SCHEMAS);
    let versions: serde_json::Value = fs::read_to_string(schemas.join("versions.json"))
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
        .map_err(|e| vec![format!("{SCHEMAS}/versions.json: {e}")])?;
    let version = versions
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.get("version").and_then(serde_json::Value::as_u64))
        .max()
        .ok_or_else(|| vec![format!("{SCHEMAS}/versions.json: no version")])?;
    let mut names: Vec<String> = fs::read_dir(&schemas)
        .map_err(|e| vec![format!("{SCHEMAS}: {e}")])?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| Path::new(name).extension().is_some_and(|ext| ext == "json"))
        .collect();
    names.sort();
    let dest = public.join(format!("contract/schemas/v{version}"));
    let mut errors = Vec::new();
    if let Err(e) = fs::create_dir_all(&dest) {
        return Err(vec![format!("{}: {e}", dest.display())]);
    }
    for name in &names {
        if let Err(e) = fs::copy(schemas.join(name), dest.join(name)) {
            errors.push(format!("{SCHEMAS}/{name}: {e}"));
        }
    }
    errors.extend(write(
        &dest.join("index.md"),
        &schemas_index(facts, version, &names),
    ));
    if errors.is_empty() {
        Ok(version)
    } else {
        Err(errors)
    }
}

/// The schemas' `index.md`: each operation's input and output files.
fn schemas_index(facts: &Facts, version: u64, names: &[String]) -> String {
    let here = format!("{}contract/schemas/v{version}/", facts.base);
    let raw = raw_url(facts);
    let mut out = format!(
        "# The tool contract's schemas, version {version}\n\n\
         Source: https://github.com/{REPO}/tree/{}/{SCHEMAS}\n\n\
         The JSON Schema of each operation's input and of its answer, for version {version} of the \
         tool contract, as `shuyi schema` prints them. What each operation does is in [the tool \
         contract]({raw}docs/contract.md), and [versions.json]({here}versions.json) lists every \
         version with its fingerprint.\n\n\
         | Operation | Input | Output |\n| --------- | ----- | ------ |\n",
        facts.commit
    );
    let file = |name: String| {
        if names.contains(&name) {
            format!("[{name}]({here}{name})")
        } else {
            "none".to_owned()
        }
    };
    let ops: BTreeSet<&str> = names
        .iter()
        .filter_map(|name| {
            name.strip_suffix(".input.json")
                .or_else(|| name.strip_suffix(".output.json"))
        })
        .collect();
    for op in ops {
        let _ = writeln!(
            out,
            "| `{op}` | {} | {} |",
            file(format!("{op}.input.json")),
            file(format!("{op}.output.json"))
        );
    }
    out
}

/// The repository's files at the commit, as raw text.
fn raw_url(facts: &Facts) -> String {
    format!("https://raw.githubusercontent.com/{REPO}/{}/", facts.commit)
}

/// What `llms.txt` lists.
struct Listing<'a> {
    header: &'a str,
    facts: &'a Facts,
    /// The most bytes of a topic's file.
    cap: usize,
    topics: &'a [Part],
    sections: &'a [(&'a Page, Vec<&'a Page>)],
    /// The pages the topics hold, and the lists' own.
    in_full: &'a [(&'a Page, String)],
    full_bytes: usize,
    /// The contract's version whose schemas are on the site.
    schemas: u64,
    /// The released versions' copies, newest first (`0.2`).
    released: &'a [String],
}

/// `llms.txt`, in llmstxt.org's shape.
fn llms_txt(listing: &Listing) -> String {
    let facts = listing.facts;
    let base = &facts.base;
    let raw = raw_url(facts);
    let short = facts.commit.get(..7).unwrap_or(&facts.commit);
    let mut out = format!("{}\n\n", listing.header.trim_end());
    let _ = write!(
        out,
        "This copy documents Shuyi Engine {} at commit [`{short}`](https://github.com/{REPO}/commit/{}), \
         of {}. It follows the `main` branch and changes with each merge, so a game on a released \
         version reads its version's copy, under *Released versions*.\n\n\
         In a game, `cargo shuyi docs <words>` comes first: it searches the docs of the engine the \
         game pins. Here, fetch the one topic whose questions are yours.\n\n\
         ## The docs by topic\n\n\
         Learn, cut into files of at most {} bytes, without its passages for a newcomer to \
         programming, to making games or to Rust.\n\n",
        facts.version,
        facts.commit,
        facts.date,
        thousands(listing.cap as u64)
    );
    for part in listing.topics {
        let _ = writeln!(
            out,
            "- [{}]({base}{}): {} ({} bytes)",
            part.title,
            part.file(),
            part.answers,
            thousands(part.text.len() as u64)
        );
    }
    out.push_str("\n## Read one page at a time\n\n");
    out.push_str(&lists(listing));
    let version = listing.schemas;
    let _ = write!(
        out,
        "\n## Contract\n\n\
         - [The tool contract]({raw}docs/contract.md): the operations an agent, CI or a person runs \
         on a game, each with a typed input and a typed answer, on the command line or over MCP\n\
         - [Its schemas, version {version}]({base}contract/schemas/v{version}/index.md): the JSON \
         Schema of each operation's input and answer\n\
         \n## Changes\n\n\
         - [The change feed]({base}changes/index.md): what a game sees change, as it lands on \
         `main`, newest first: each signature changed, removed or added, each `Breaking:` and \
         `Behaviour:` line, and how a game's code moves over a break; search it for your \
         `Cargo.lock`'s engine commit\n\
         - [The same as JSON]({base}changes/changes.json): every entry, with each commit and field\n\
         \n## API\n\n\
         - [Each crate's API]({base}{}{}.md): a line per crate, with its rustdoc and its items as \
         text\n",
        parts::DIR,
        parts::API
    );
    out.push_str("\n## Released versions\n\n");
    if listing.released.is_empty() {
        out.push_str("None yet.\n");
    }
    for version in listing.released {
        let _ = writeln!(
            out,
            "- [Shuyi Engine {version}]({base}v{version}/llms-full.txt): every page of Learn, as released"
        );
    }
    let _ = write!(
        out,
        "\n## Optional\n\n\
         - [The ADRs]({raw}docs/adr/README.md): why each technical choice was made, a record each\n\
         - [The roadmap]({raw}docs/ROADMAP.md): the order the work is done in, and what is parked\n\
         - [Every topic in one file]({base}llms-full.txt): {} bytes to download and search, not to \
         read whole\n",
        thousands(listing.full_bytes as u64)
    );
    out
}

/// `llms.txt`'s lines for the pages in no topic: one for each section whose
/// twin lists its pages ([`page_list`]), and one for each page in neither,
/// such as one written whole for a newcomer.
fn lists(listing: &Listing) -> String {
    let base = &listing.facts.base;
    let mut out = String::new();
    for (section, pages) in listing.sections {
        if section.is_list() {
            let _ = write!(
                out,
                "- [{}]({base}{}index.md), the list of its {} pages",
                section.title,
                section.url,
                pages.len()
            );
            match &section.description {
                Some(description) => {
                    let _ = writeln!(out, ": {description}");
                }
                None => out.push('\n'),
            }
            continue;
        }
        for page in std::iter::once(section).chain(pages) {
            if !listing.in_full.iter().any(|(held, _)| held == page) {
                out.push_str(&page_line(page, base));
            }
        }
    }
    out
}

/// `llms/api.md`: the links of each crate's API.
fn api_md(facts: &Facts, crates: &[Crate]) -> String {
    let base = &facts.base;
    let mut out = format!(
        "# Shuyi Engine {}: each crate's API\n\n\
         Each crate's API is rustdoc's HTML, and its items as text: a line each, its signature, \
         its first doc sentence and the names other engines use for it (its doc aliases), to read \
         or search whole.\n\n",
        facts.version
    );
    for krate in crates {
        let _ = writeln!(
            out,
            "- [`{0}`]({base}api/{0}/index.html): rustdoc's HTML, and [its items as \
             text]({base}api/{0}.txt). {1}",
            krate.lib, krate.description
        );
    }
    out
}

/// The folders of the site `pages.yml` alone writes, which a build in CI's
/// `site` job has not: the links into them aren't checked against
/// `public`. A link into `api/` is still held to the crates of
/// `site/data/api.toml` (ticket 3955).
struct Unbuilt<'a> {
    /// The folders, each with its `/` (`api/`, `changes/`).
    dirs: &'a [&'a str],
    /// The rustdoc names of `api.toml`'s crates.
    api_libs: &'a [&'a str],
}

/// The rustdoc name an API link's `path` (`api/<lib>/index.html` or
/// `api/<lib>.txt`) names, if it is one of those.
fn api_link_lib(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("api/")?;
    rest.strip_suffix("/index.html")
        .or_else(|| rest.strip_suffix(".txt"))
        .filter(|lib| !lib.is_empty() && !lib.contains('/'))
}

/// Every link of `text`, the file `name`, that names no file: one to the site, in `public`
/// (but one into a folder of `unbuilt`, and there an API link to a crate
/// of no row of `api.toml`), and one to the repository at the commit, in
/// the checkout at `root`.
fn check_links(
    name: &str,
    text: &str,
    facts: &Facts,
    root: &Path,
    public: &Path,
    unbuilt: &Unbuilt,
) -> Vec<String> {
    let at_commit = [
        raw_url(facts),
        format!("https://github.com/{REPO}/blob/{}/", facts.commit),
        format!("https://github.com/{REPO}/tree/{}/", facts.commit),
    ];
    let mut errors = Vec::new();
    for (event, range) in Parser::new_ext(text, extensions()).into_offset_iter() {
        let Event::Start(Tag::Link { dest_url, .. }) = event else {
            continue;
        };
        let line = text[..range.start].matches('\n').count() + 1;
        let cut = |path: &str| path.split(['#', '?']).next().unwrap_or_default().to_owned();
        if let Some(rest) = dest_url.strip_prefix(facts.base.as_str()) {
            let mut path = cut(rest);
            if path.is_empty() || path.ends_with('/') {
                path.push_str("index.html");
            }
            let unchecked = unbuilt.dirs.iter().any(|dir| path.starts_with(dir));
            if unchecked && unbuilt.dirs.contains(&"api/") && path.starts_with("api/") {
                // Its shape, as pages.yml will write it: a crate of the list.
                if !api_link_lib(&path).is_some_and(|lib| unbuilt.api_libs.contains(&lib)) {
                    errors.push(format!(
                        "{name}:{line}: {dest_url} names no crate of site/data/api.toml \
                         (api/<crate>/index.html or api/<crate>.txt, which pages.yml writes)"
                    ));
                }
            } else if !unchecked && !public.join(&path).is_file() {
                errors.push(format!(
                    "{name}:{line}: {dest_url} names no file in {}",
                    public.display()
                ));
            }
        } else if let Some(rest) = at_commit
            .iter()
            .find_map(|prefix| dest_url.strip_prefix(prefix.as_str()))
        {
            let path = cut(rest);
            if !root.join(&path).exists() {
                errors.push(format!(
                    "{name}:{line}: {dest_url} names {path}, which isn't in the checkout"
                ));
            }
        }
    }
    errors
}
