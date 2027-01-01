//! The skills' entries and manifests, the resources' list and texts, the
//! unknown URIs, and the limits a host loads a skill within.

use std::collections::BTreeMap;

use super::*;

/// The most files of a skill Claude Code loads.
const MAX_FILES: usize = 100;
/// The most bytes of a skill Claude Code loads.
const MAX_SKILL_BYTES: usize = 400_000;
/// The most bytes of a text file Claude Code loads.
const MAX_FILE_BYTES: usize = 100_000;

/// What keeps `skill` from loading as a skill in Claude Code: too many
/// files or bytes, a file too big, or one that isn't text.
fn unloadable(skill: &Skill) -> Vec<String> {
    let mut out = Vec::new();
    if skill.files.len() > MAX_FILES {
        out.push(format!("{}: {} files", skill.name, skill.files.len()));
    }
    let total: usize = skill.files.values().map(Vec::len).sum();
    if total > MAX_SKILL_BYTES {
        out.push(format!("{}: {total} bytes", skill.name));
    }
    for (path, bytes) in &skill.files {
        if bytes.len() > MAX_FILE_BYTES {
            out.push(format!("{}/{path}: {} bytes", skill.name, bytes.len()));
        }
        if std::str::from_utf8(bytes).is_err() {
            out.push(format!("{}/{path}: not UTF-8", skill.name));
        }
    }
    out
}

#[test]
fn every_skill_of_the_pack_loads_in_a_host() {
    let problems: Vec<String> = Pack::embedded()
        .skills
        .iter()
        .flat_map(unloadable)
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn a_skill_too_big_or_not_text_is_found() {
    let skill = |files: Vec<(String, Vec<u8>)>| Skill {
        name: "big".to_owned(),
        files: files.into_iter().collect::<BTreeMap<_, _>>(),
    };
    let many = skill(
        (0..=MAX_FILES)
            .map(|i| (format!("{i}.md"), b"x".to_vec()))
            .collect(),
    );
    assert_eq!(unloadable(&many), ["big: 101 files"]);
    let heavy = skill(
        (0..5)
            .map(|i| (format!("{i}.md"), vec![b'x'; MAX_FILE_BYTES - 10]))
            .collect(),
    );
    assert_eq!(unloadable(&heavy), ["big: 499950 bytes"]);
    let one = skill(vec![("a.md".to_owned(), vec![b'x'; MAX_FILE_BYTES + 1])]);
    assert_eq!(unloadable(&one), ["big/a.md: 100001 bytes"]);
    let binary = skill(vec![("a.png".to_owned(), vec![0x89, 0xff, 0xfe])]);
    assert_eq!(unloadable(&binary), ["big/a.png: not UTF-8"]);
}

#[test]
fn skills_list_answers_each_skill_with_its_frontmatter_and_manifest() {
    let pack = Pack::embedded();
    let entries = skills();
    assert_eq!(entries.len(), pack.skills.len());
    assert!(entries.len() >= 18, "{}", entries.len());
    let uris: Vec<&str> = entries.iter().map(|e| e["uri"].as_str().unwrap()).collect();
    assert!(uris.is_sorted(), "{uris:?}");
    for (entry, skill) in entries.iter().zip(&pack.skills) {
        let uri = entry["uri"].as_str().unwrap();
        let name = uri
            .strip_prefix(SKILL)
            .and_then(|rest| rest.strip_suffix("/SKILL.md"))
            .unwrap();
        assert_eq!(entry["frontmatter"]["name"], name, "{uri}");
        assert_eq!(name, skill.name);
        assert!(entry["frontmatter"]["description"].is_string(), "{uri}");
        // Every field as written: the pack's own in `metadata` too.
        assert!(
            entry["frontmatter"]["metadata"]["version"].is_string(),
            "{uri}"
        );
        let manifest = entry["resources"].as_array().unwrap();
        assert_eq!(manifest.len(), skill.files.len(), "{uri}");
        assert!(manifest.iter().any(|file| file["uri"] == uri), "{uri}");
        for file in manifest {
            let at = file["uri"].as_str().unwrap();
            let read = read(at).unwrap();
            let text = read["contents"][0]["text"].as_str().unwrap();
            assert_eq!(file["digest"], digest(text.as_bytes()), "{at}");
            assert_eq!(file["size"], text.len(), "{at}");
            let mime = read["contents"][0]["mimeType"].as_str().unwrap();
            let markdown = std::path::Path::new(at)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"));
            assert_eq!(mime == MARKDOWN, markdown, "{at}: {mime}");
        }
    }
}

#[test]
fn the_digest_is_the_standard_sha256() {
    assert_eq!(
        digest(b"abc"),
        "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn skills_get_answers_the_entry_of_a_skill_md() {
    let input = skill("skill://shuyi-input/SKILL.md").unwrap();
    let listed = skills();
    assert!(listed.contains(&input));
    for uri in [
        "skill://nope/SKILL.md",
        "skill://shuyi-input/example.ron",
        "skill://shuyi-input",
        "shuyi://learn/book/actions.md",
        "",
    ] {
        assert_eq!(skill(uri), None, "{uri}");
    }
}

#[test]
fn a_skill_file_reads_as_its_bytes() {
    let read = read("skill://shuyi-test/example.ron").unwrap();
    let file = Pack::embedded().skill("shuyi-test").unwrap().files["example.ron"].clone();
    assert_eq!(
        read["contents"][0]["text"].as_str().unwrap().as_bytes(),
        file.as_slice()
    );
    assert_eq!(read["contents"][0]["mimeType"], PLAIN);
    assert_eq!(read["contents"][0]["uri"], "skill://shuyi-test/example.ron");
}

#[test]
fn a_page_reads_as_its_twin() {
    let read = read("shuyi://learn/book/actions.md").unwrap();
    let page = read["contents"][0]["text"].as_str().unwrap();
    assert!(page.starts_with("# Actions, never keys\n\n"), "{page}");
    assert!(
        !page.contains("{%") && !page.contains("{{ snippet"),
        "{page}"
    );
    assert_eq!(read["contents"][0]["mimeType"], MARKDOWN);
}

#[test]
fn a_guide_reads_as_its_file() {
    let read = read("shuyi://guides/isometric.md").unwrap();
    let file = include_str!("../../../../../docs/guides/isometric.md").replace("\r\n", "\n");
    assert_eq!(read["contents"][0]["text"], file.trim_end());
    assert_eq!(read["contents"][0]["mimeType"], MARKDOWN);
}

#[test]
fn every_learn_chunk_reads_at_its_anchor() {
    let chunks = crate::contract::docs::corpus::chunks();
    let learn = chunks
        .iter()
        .filter_map(|c| Some((c, c.path.strip_prefix("site/content/learn/")?)));
    for (chunk, path) in learn {
        let uri = match &chunk.anchor {
            Some(anchor) => format!("{LEARN}{path}#{anchor}"),
            None => format!("{LEARN}{path}"),
        };
        let read = read(&uri).unwrap_or_else(|| panic!("{uri}"));
        let text = read["contents"][0]["text"].as_str().unwrap();
        for line in chunk.text.lines() {
            assert!(text.contains(line.trim()), "{uri} has no line {line:?}");
        }
        assert_eq!(read["contents"][0]["uri"], uri.as_str());
    }
}

#[test]
fn a_guide_reads_at_an_anchor() {
    let read = read("shuyi://guides/isometric.md").unwrap();
    let whole = read["contents"][0]["text"].as_str().unwrap();
    let heading = whole.lines().find_map(|l| l.strip_prefix("## ")).unwrap();
    let anchor = crate::contract::docs::corpus::slug(heading);
    let section = super::read(&format!("shuyi://guides/isometric.md#{anchor}")).unwrap();
    let text = section["contents"][0]["text"].as_str().unwrap();
    assert!(text.starts_with(&format!("## {heading}")), "{text}");
}

#[test]
fn a_schema_reads_as_shuyi_schema_prints_it() {
    let files = crate::contract::schemas();
    for name in ["run.output", "session.step.output"] {
        let read = read(&format!("{SCHEMA}{name}")).unwrap();
        let file = files
            .iter()
            .find(|f| f.name == format!("{name}.json"))
            .unwrap();
        assert_eq!(read["contents"][0]["text"], file.text, "{name}");
        assert_eq!(read["contents"][0]["mimeType"], JSON);
    }
}

#[test]
fn the_list_is_the_skills_on_the_old_protocol_then_the_pages_the_guides_and_the_schemas() {
    let skills = Pack::embedded().skills.len();
    let pages = corpus::learn_pages().len();
    let guides = corpus::guides().len();
    let schemas = crate::contract::schemas().len();
    let old = list(false);
    let new = list(true);
    assert_eq!(old.len(), skills + pages + guides + schemas);
    assert_eq!(new.len(), pages + guides + schemas);
    assert_eq!(old[skills..], new[..]);
    let uris: Vec<&str> = old.iter().map(|r| r["uri"].as_str().unwrap()).collect();
    let (skill_md, rest) = uris.split_at(skills);
    let (learn, rest) = rest.split_at(pages);
    let (guide, schema) = rest.split_at(guides);
    assert!(
        skill_md
            .iter()
            .all(|u| u.starts_with(SKILL) && u.ends_with("/SKILL.md"))
    );
    assert!(learn.iter().all(|u| u.starts_with(LEARN)), "{learn:?}");
    assert!(guide.iter().all(|u| u.starts_with(GUIDES)), "{guide:?}");
    assert!(schema.iter().all(|u| u.starts_with(SCHEMA)), "{schema:?}");
    assert!(skill_md.is_sorted() && learn.is_sorted(), "{uris:?}");
    let input = &old[uris
        .iter()
        .position(|u| *u == "skill://shuyi-input/SKILL.md")
        .unwrap()];
    assert!(input["description"].as_str().is_some_and(|d| d.len() > 10));
    let actions = &old[uris
        .iter()
        .position(|u| *u == "shuyi://learn/book/actions.md")
        .unwrap()];
    assert_eq!(actions["title"], "Actions, never keys");
    let isometric = old
        .iter()
        .find(|r| r["uri"] == "shuyi://guides/isometric.md")
        .unwrap();
    assert_eq!(isometric["title"], "Isometric (planned)");
    // Each one listed reads.
    for uri in uris {
        assert!(read(uri).is_some(), "{uri}");
    }
}

#[test]
fn an_unknown_uri_is_none() {
    for uri in [
        "shuyi://learn/nope.md",
        "shuyi://learn/",
        "shuyi://guides/nope.md",
        "shuyi://learn/book/actions.md#nope",
        "shuyi://guides/isometric.md#nope",
        "shuyi://guides/",
        "shuyi://schema/nope",
        "skill://shuyi-input/nope.md",
        "skill://nope/SKILL.md",
        "skill://shuyi-input",
        "shuyi://skills/shuyi-input/SKILL.md",
        "file:///SKILL.md",
        "",
    ] {
        assert_eq!(read(uri), None, "{uri}");
    }
}
