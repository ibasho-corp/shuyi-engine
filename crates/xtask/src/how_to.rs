//! The how-to pages (ticket 2843): one page of the website's Learn for each
//! skill of the pack, `skills/<name>/SKILL.md`, written into
//! `site/content/learn/how-to/` by `cargo xtask site-data` before Zola runs,
//! and never committed (`.gitignore`). The skill stays the one home of a
//! task's steps: a page that reads badly is fixed in its skill.
//!
//! A page is its skill's body after its front matter and its title, with
//! its title and description in Zola's front matter, a first line saying
//! who it is written for and where its source is, a link to another
//! skill's `SKILL.md` made that skill's page, a link to any other file
//! made its address on GitHub, and a `{{` or `{%` that Zola would read
//! as a shortcode escaped ([`escape_zola`]).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::guides;

/// The skill pack, from the repository's root.
pub const SKILLS: &str = "skills";
/// The section the pages are written to, under the site's folder.
const SECTION: &str = "content/learn/how-to";
/// Where a file of the repository is read on GitHub.
const BLOB: &str = "https://github.com/ibasho-corp/shuyi-engine/blob/main/";

/// One skill: its folder's name and its `SKILL.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// Its folder's name, `shuyi-input`.
    pub name: String,
    /// Its `SKILL.md`, front matter and all.
    pub text: String,
}

/// The pack's `README.md` and its skills, by name, from the repository at
/// `root`.
pub fn read(root: &Path) -> Result<(String, Vec<Skill>), String> {
    let dir = root.join(SKILLS);
    let readme = fs::read_to_string(dir.join("README.md"))
        .map_err(|e| format!("{SKILLS}/README.md: {e}"))?;
    let mut skills = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("{SKILLS}: {e}"))? {
        let path = entry.map_err(|e| format!("{SKILLS}: {e}"))?.path();
        let file = path.join("SKILL.md");
        if !file.is_file() {
            continue;
        }
        let name = path
            .file_name()
            .map_or_default(|name| name.to_string_lossy().into_owned());
        let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        skills.push(Skill { name, text });
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    if skills.is_empty() {
        return Err(format!("{SKILLS}: no skill (a folder with a SKILL.md)"));
    }
    Ok((readme, skills))
}

/// `text`'s front matter (between its first two `---` lines) and the rest;
/// no front matter when it doesn't open with one.
fn split_front(text: &str) -> (&str, &str) {
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return ("", text);
    };
    match rest.find("\n---") {
        Some(end) => {
            let after = &rest[end + 4..];
            (
                &rest[..end],
                after.split_once('\n').map_or("", |(_, body)| body),
            )
        }
        None => ("", text),
    }
}

/// The value of the front matter's line `key: value`, its quotes taken off.
fn field<'a>(front: &'a str, key: &str) -> Option<&'a str> {
    front.lines().find_map(|line| {
        let value = line.strip_prefix(key)?.strip_prefix(':')?.trim();
        Some(value.trim_matches(|c| c == '"' || c == '\''))
    })
}

/// The skill's title, its first `# ` heading, and its body after it.
fn title_and_body(body: &str) -> (String, &str) {
    let body = body.trim_start_matches(['\n', '\r']);
    match body.strip_prefix("# ") {
        Some(titled) => {
            let (title, rest) = titled.split_once('\n').unwrap_or((titled, ""));
            (title.trim().to_owned(), rest)
        }
        None => (String::new(), body),
    }
}

/// Where a link of the skill `name` to `target` goes on the site: another
/// skill's page, a file's address on GitHub, or `target` itself when it
/// leaves the repository.
pub fn site_target(name: &str, target: &str) -> String {
    if target.starts_with('#') || target.contains("://") || target.starts_with("mailto:") {
        return target.to_owned();
    }
    let (path, anchor) = match target.split_once('#') {
        Some((path, anchor)) => (path, format!("#{anchor}")),
        None => (target, String::new()),
    };
    let mut parts: Vec<&str> = vec![SKILLS, name];
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return target.to_owned();
                }
            }
            part => parts.push(part),
        }
    }
    if let [skills, other, file] = parts.as_slice()
        && *skills == SKILLS
        && *file == "SKILL.md"
    {
        return format!("@/learn/how-to/{other}.md{anchor}");
    }
    format!("{BLOB}{}{anchor}", parts.join("/"))
}

/// `text` with each `{{` or `{%` that opens what Zola reads as a shortcode,
/// a name and `(` (`{{ youtube(id="x") }}`), escaped as Zola escapes one,
/// `{{/*` … `*/}}`, so it shows as written. Any other, a workflow's
/// `${{ github.sha }}`, Zola shows as it is, and its escape would show too
/// (Zola 0.21, checked on the pack's pages), so it stays.
pub fn escape_zola(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("{{").into_iter().chain(rest.find("{%")).min() {
        let opener = &rest[at..at + 2];
        let closer = if opener == "{{" { "}}" } else { "%}" };
        out.push_str(&rest[..at]);
        let after = &rest[at + 2..];
        if let Some(end) = after.find(closer).filter(|&end| is_call(&after[..end])) {
            let _ = write!(out, "{opener}/*{}*/{closer}", &after[..end]);
            rest = &after[end + 2..];
        } else {
            out.push_str(opener);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Whether `inner`, what a `{{` … `}}` holds, is a shortcode's call as Zola
/// reads one: a name of letters, digits and `_`, then `(`.
fn is_call(inner: &str) -> bool {
    let inner = inner.trim_start();
    let name = inner
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(inner, |end| &inner[..end]);
    !name.is_empty() && inner[name.len()..].trim_start().starts_with('(')
}

/// A TOML basic string of `text`.
fn toml_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The page of `skill`, its `weight` in the section.
pub fn page(skill: &Skill, weight: usize) -> Result<String, String> {
    let source = format!("{SKILLS}/{}/SKILL.md", skill.name);
    let (front, body) = split_front(&skill.text);
    let (title, body) = title_and_body(body);
    if title.is_empty() {
        return Err(format!("{source}: no `# ` title after its front matter"));
    }
    let description =
        field(front, "description").map_or_else(|| guides::description(&skill.text), str::to_owned);
    let mut out = String::from("+++\n");
    let _ = writeln!(out, "title = {}", toml_string(&title));
    let _ = writeln!(out, "description = {}", toml_string(&description));
    let _ = writeln!(out, "weight = {weight}\n+++\n");
    let _ = writeln!(
        out,
        "<!-- Written from {source} by `cargo xtask site-data`: edit that. -->\n"
    );
    let _ = writeln!(
        out,
        "*Written for a coding agent, as the skill `{}`; a person follows the same steps by hand. \
         Its source: [`{source}`]({BLOB}{source}).*\n",
        skill.name
    );
    let linked = guides::map_links(body, |target| site_target(&skill.name, target));
    out.push_str(&escape_zola(linked.trim_start_matches('\n')));
    Ok(out)
}

/// The section's pages: `_index.md`, then each skill's `<name>.md`, in the
/// order the pack's `README.md` links them, then any it doesn't, by name.
pub fn site_pages(readme: &str, skills: &[Skill]) -> Result<Vec<(String, String)>, String> {
    let order: Vec<String> = guides::links(readme)
        .into_iter()
        .filter_map(|target| target.strip_suffix("/SKILL.md").map(str::to_owned))
        .collect();
    let rank = |name: &str| order.iter().position(|n| n == name).unwrap_or(order.len());
    let mut sorted: Vec<&Skill> = skills.iter().collect();
    sorted.sort_by(|a, b| rank(&a.name).cmp(&rank(&b.name)).then(a.name.cmp(&b.name)));
    let mut pages = vec![("_index.md".to_owned(), index())];
    for (n, skill) in sorted.into_iter().enumerate() {
        pages.push((format!("{}.md", skill.name), page(skill, (n + 1) * 10)?));
    }
    Ok(pages)
}

/// The section's own page: what it is, and the list its template adds.
fn index() -> String {
    format!(
        "+++\ntitle = \"How-to\"\ndescription = \"Each task of making a game on Shuyi Engine, step \
         by step: one page for each skill of the engine's skill pack.\"\nsort_by = \"weight\"\n\
         template = \"errors.html\"\npage_template = \"page.html\"\n\n\
         # llms-full.txt leaves the pages out: an agent has the skills\n\
         # themselves (cargo xtask llms, ticket 2843).\n[extra]\nskills = true\n+++\n\n\
         <!-- Written from {SKILLS}/ by `cargo xtask site-data`. -->\n\n\
         Each page here is a task, step by step: start a game, add a screen, import art, test, \
         ship. They are the engine's skill pack, which a coding agent reads as it works, and a \
         person follows by hand. Each skill's worked example runs on a new game in the engine's \
         CI, so its steps work at this commit. The book's chapters say why the engine works as \
         it does; these pages say what to do.\n"
    )
}

/// Writes the how-to pages of the repository at `root` into the site in
/// `site`, its section made again from nothing.
pub fn write_site(root: &Path, site: &Path) -> Result<(), String> {
    let (readme, skills) = read(root)?;
    let pages = site_pages(&readme, &skills)?;
    let dir = site.join(SECTION);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for (name, text) in pages {
        let path = dir.join(&name);
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(text: &str) -> Skill {
        Skill {
            name: "shuyi-input".to_owned(),
            text: text.to_owned(),
        }
    }

    const TEXT: &str = "---\nname: shuyi-input\ndescription: Use when reading input.\n\
                        license: MIT OR Apache-2.0\n---\n\n# Input: actions, never keys\n\n\
                        Read [the screen skill](../shuyi-screen/SKILL.md#steps), then run \
                        [the example](example.ron) and [a reference](references/keys.md).\n";

    #[test]
    fn the_title_comes_from_the_heading_and_the_front_matter_goes() {
        let page = page(&skill(TEXT), 10).unwrap();
        assert!(page.starts_with(
            "+++\ntitle = \"Input: actions, never keys\"\ndescription = \"Use when reading input.\"\n\
             weight = 10\n+++\n"
        ), "{page}");
        assert!(!page.contains("name: shuyi-input"), "{page}");
        assert!(!page.contains("# Input"), "{page}");
        assert!(
            page.contains(&format!(
                "Its source: [`skills/shuyi-input/SKILL.md`]({BLOB}skills/shuyi-input/SKILL.md)"
            )),
            "{page}"
        );
    }

    #[test]
    fn a_link_to_another_skill_becomes_its_page() {
        let page = page(&skill(TEXT), 10).unwrap();
        assert!(
            page.contains("[the screen skill](@/learn/how-to/shuyi-screen.md#steps)"),
            "{page}"
        );
    }

    #[test]
    fn a_link_to_a_file_of_the_skill_becomes_its_github_address() {
        let page = page(&skill(TEXT), 10).unwrap();
        assert!(
            page.contains(&format!(
                "[the example]({BLOB}skills/shuyi-input/example.ron)"
            )),
            "{page}"
        );
        assert!(
            page.contains(&format!("({BLOB}skills/shuyi-input/references/keys.md)")),
            "{page}"
        );
        assert_eq!(
            site_target("shuyi-input", "../../docs/contract.md#x"),
            format!("{BLOB}docs/contract.md#x")
        );
        assert_eq!(
            site_target("shuyi-input", "https://rustup.rs"),
            "https://rustup.rs"
        );
        assert_eq!(site_target("shuyi-input", "#steps"), "#steps");
    }

    #[test]
    fn a_shortcodes_call_comes_out_escaped_and_a_workflows_expression_as_written() {
        assert_eq!(
            escape_zola("`{{ youtube(id=\"x\") }}` and {% note() %}"),
            "`{{/* youtube(id=\"x\") */}}` and {%/* note() */%}"
        );
        // Zola shows these as they are, and would show an escape too.
        let workflow = "a `${{ x }}`, `${{ github.sha ||\n github.ref }}` b {% raw %} c {{ open";
        assert_eq!(escape_zola(workflow), workflow);
    }

    #[test]
    fn the_pages_follow_the_packs_readme() {
        let readme =
            "- [`shuyi-screen`](shuyi-screen/SKILL.md), [`shuyi-input`](shuyi-input/SKILL.md)\n";
        let screen = Skill {
            name: "shuyi-screen".to_owned(),
            text: "---\ndescription: Use when making a screen.\n---\n# Screens\n\nSteps.\n"
                .to_owned(),
        };
        let other = Skill {
            name: "shuyi-aaa".to_owned(),
            text: "# Other\n\nIts first sentence. Then more.\n".to_owned(),
        };
        let pages = site_pages(readme, &[skill(TEXT), screen, other]).unwrap();
        let names: Vec<&str> = pages.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "_index.md",
                "shuyi-screen.md",
                "shuyi-input.md",
                "shuyi-aaa.md"
            ]
        );
        assert!(
            pages[3].1.contains("description = \"Its first sentence.\""),
            "{}",
            pages[3].1
        );
        let untitled = Skill {
            name: "shuyi-x".to_owned(),
            text: "---\ndescription: d\n---\nNo title.\n".to_owned(),
        };
        assert_eq!(
            site_pages(readme, &[untitled]),
            Err("skills/shuyi-x/SKILL.md: no `# ` title after its front matter".to_owned())
        );
    }

    #[test]
    fn every_skill_of_the_pack_makes_a_page() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (readme, skills) = read(&root).unwrap();
        let pages = site_pages(&readme, &skills).unwrap();
        assert_eq!(pages.len(), skills.len() + 1);
        for (name, text) in &pages[1..] {
            assert!(text.contains("Its source: [`skills/"), "{name}");
        }
    }
}
