use std::fs;
use std::path::Path;

use super::super::super::HitKind;
use super::super::{Chunk, chunks};
use super::*;

fn repository(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()))
        .replace("\r\n", "\n")
}

/// A chunk as a hit prints it.
fn place(chunk: &Chunk) -> String {
    chunk
        .anchor
        .as_ref()
        .map_or_else(|| chunk.path.clone(), |a| format!("{}#{a}", chunk.path))
}

#[test]
fn every_chunk_opens_by_the_path_its_hit_prints() {
    for chunk in chunks() {
        let place = place(&chunk);
        let text = read(&place).unwrap_or_else(|error| panic!("{place}: {error}"));
        for line in chunk.text.lines() {
            assert!(text.contains(line.trim()), "{place} has no line {line:?}");
        }
    }
}

#[test]
fn an_examples_file_is_read_as_it_is_in_the_repository() {
    for path in [
        "examples/snake/src/rules.rs",
        "examples/snake/tests/golden.rs",
    ] {
        assert_eq!(read(path).unwrap(), repository(path), "{path}");
    }
}

#[test]
fn a_page_is_read_whole_under_its_title() {
    let page = learn_page("book/actions.md").unwrap();
    let text = read("site/content/learn/book/actions.md").unwrap();
    assert_eq!(text, format!("# {}\n\n{}", page.title, page.text));
}

#[test]
fn a_section_runs_to_the_next_heading_of_its_level() {
    let path = "site/content/learn/book/actions.md";
    let whole = read(path).unwrap();
    let headings = anchored_headings(&whole);
    assert!(headings.len() > 1);
    for (at, heading) in headings.iter().enumerate() {
        let section = read(&format!("{path}#{}", heading.anchor)).unwrap();
        let marks = "#".repeat(heading.level);
        let first = format!("{marks} {}", heading.text);
        assert_eq!(section.lines().next(), Some(first.as_str()));
        let next = headings[at + 1..].iter().find(|h| h.level <= heading.level);
        let read_lines = section.lines().count();
        match next {
            Some(next) => assert!(read_lines <= next.line - heading.line, "{section}"),
            None => assert!(whole.trim_end().ends_with(&section), "{section}"),
        }
    }
}

#[test]
fn a_skill_a_guide_a_code_and_the_catalog_open() {
    let skill = read("skills/shuyi-new-game/SKILL.md#sounds").unwrap();
    assert!(skill.starts_with("## "), "{skill}");
    assert!(skill.contains("play_sound("), "{skill}");
    let guide = read("docs/guides/isometric.md").unwrap();
    assert!(guide.starts_with("# "), "{guide}");
    let code = read("crates/cli/errors/SH0001.md").unwrap();
    assert!(code.starts_with("# SH0001: "), "{code}");
    let catalog = read("docs/modules.ron").unwrap();
    assert_eq!(catalog, repository("docs/modules.ron"));
    let module = read("docs/modules.ron#shuyi-ecs").unwrap();
    assert!(module.starts_with("# shuyi-ecs, a module"), "{module}");
}

#[test]
fn a_misspelt_name_names_the_right_one() {
    let error = read("examples/snake/src/rule.rs").unwrap_err();
    assert!(error.contains("`examples/snake/src/rules.rs`"), "{error}");
    let error = read("rules.rs").unwrap_err();
    assert!(error.contains("/rules.rs`"), "{error}");
    let error = read("skills/shuyi-new-game/SKILL.md#sound").unwrap_err();
    assert!(error.contains("nearest: `sounds`"), "{error}");
    let error = read("docs/modules.ron#shuyi-esc").unwrap_err();
    assert!(error.contains("`shuyi-ecs`"), "{error}");
    let error = read("examples/snake/src/rules.rs#x").unwrap_err();
    assert!(error.contains("has no sections"), "{error}");
    // Nothing but what is embedded: no file on disk.
    for outside in ["../Cargo.toml", "skills/../Cargo.toml", "Cargo.toml"] {
        assert!(read(outside).is_err(), "{outside}");
    }
}

#[test]
fn the_letters_that_differ_are_counted() {
    assert_eq!(distance("", "abc"), 3);
    assert_eq!(distance("abc", ""), 3);
    assert_eq!(distance("kitten", "sitting"), 3);
    assert_eq!(distance("same", "same"), 0);
}

#[test]
fn every_kind_of_hit_has_a_path_that_is_listed() {
    let paths = paths();
    let all = chunks();
    for kind in HitKind::ALL {
        for chunk in all.iter().filter(|c| c.kind == *kind) {
            assert!(paths.contains(&chunk.path), "{}", chunk.path);
        }
    }
}
