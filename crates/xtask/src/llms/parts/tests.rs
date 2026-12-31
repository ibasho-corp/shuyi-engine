use super::*;

/// A page cut in the tests: its second heading holds one in code and one in
/// a quote, which cut nothing.
const LONG: &str = "# Long\n\nThe start, and [the end](#the-end).\n\n## One `thing`\n\nFirst.\n\n\
                    ```md\n## The end\n```\n\n> ## The end\n\n### Below\n\n## The end\n\nLast.\n";

fn topics(parts: &[(&str, &[&str])]) -> Topics {
    let mut text = "cap = 100\n".to_owned();
    for (id, pages) in parts {
        let _ = write!(
            text,
            "[[part]]\nid = \"{id}\"\ntitle = \"T {id}\"\nanswers = \"What?\"\npages = {pages:?}\n"
        );
    }
    toml::from_str(&text).unwrap()
}

fn held<'a>(source: &'a str, text: &'a str) -> Held<'a> {
    Held {
        source,
        title: "Long",
        twin: format!("https://a.invalid/{source}/index.md"),
        text,
    }
}

/// The parts over the pages `long.md` and `short.md`.
fn cut_two(parts: &[(&str, &[&str])]) -> (Vec<Part>, Vec<String>) {
    let pages = [held("long.md", LONG), held("short.md", "# Short\n")];
    cut(&topics(parts), &pages)
}

/// The one error of the parts, which starts with the list's name.
fn error(parts: &[(&str, &[&str])]) -> String {
    let (_, mut errors) = cut_two(parts);
    assert_eq!(errors.len(), 1, "{errors:?}");
    errors
        .remove(0)
        .strip_prefix("site/data/doc-parts.toml: ")
        .unwrap()
        .to_owned()
}

#[test]
fn a_page_is_cut_at_its_entries_in_two_parts() {
    let (parts, errors) = cut_two(&[
        ("a", &["long.md", "long.md#the-end"]),
        ("b", &["short.md", "long.md#one-thing"]),
    ]);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(parts[0].file(), "llms/a.md");
    assert_eq!(
        parts[0].text,
        "# T a\n\n- [Long](https://a.invalid/long.md/index.md): some of its sections; the link is \
         the whole page\n\n---\n\n# Long\n\nThe start, and \
         [the end](https://a.invalid/long.md/index.md#the-end).\n\n---\n\n## The end\n\nLast.\n"
    );
    assert_eq!(
        parts[1].text,
        "# T b\n\n- [Long](https://a.invalid/short.md/index.md)\n\
         - [Long](https://a.invalid/long.md/index.md): some of its sections; the link is the whole \
         page\n\n---\n\n# Short\n\n---\n\n## One `thing`\n\nFirst.\n\n```md\n## The end\n```\n\n\
         > ## The end\n\n### Below\n"
    );
}

#[test]
fn a_page_or_a_section_in_no_part_or_in_two_fails() {
    assert!(error(&[("a", &["long.md"])]).starts_with("no part has `short.md`"));
    let twice = error(&[("a", &["long.md", "short.md"]), ("b", &["long.md"])]);
    assert_eq!(twice, "`long.md` is in the parts twice");
    let twice = error(&[
        ("a", &["long.md", "short.md", "long.md#the-end"]),
        ("b", &["long.md#the-end"]),
    ]);
    assert_eq!(twice, "`long.md#the-end` is in the parts twice");
}

#[test]
fn a_cut_page_with_no_plain_entry_fails() {
    let e = error(&[("a", &["short.md", "long.md#the-end"])]);
    assert!(
        e.starts_with("`long.md` is cut at a heading, and no part has its start"),
        "{e}"
    );
}

#[test]
fn an_entry_that_names_nothing_fails() {
    let e = error(&[("a", &["long.md", "short.md", "gone.md"])]);
    assert!(e.starts_with("`gone.md` names no page"), "{e}");
    // `###` never cuts.
    for anchor in ["below", "gone"] {
        let entry = format!("long.md#{anchor}");
        let e = error(&[("a", &["long.md", "short.md", &entry])]);
        assert_eq!(e, format!("`{entry}` names no `##` heading of the page"));
    }
}

#[test]
fn a_part_s_id_is_a_file_name_of_its_own() {
    let pages: &[&str] = &["long.md", "short.md"];
    for id in ["api", "A b", ""] {
        let e = error(&[(id, pages)]);
        assert!(
            e.starts_with(&format!("the part `{id}` needs an id of its own")),
            "{e}"
        );
    }
    let e = error(&[("a", pages), ("a", &[])]);
    assert!(e.starts_with("the part `a` needs an id"), "{e}");
}

#[test]
fn a_part_near_its_cap_warns_and_over_it_fails() {
    let part = |bytes: usize| Part {
        id: "a".to_owned(),
        title: String::new(),
        answers: String::new(),
        text: "a".repeat(bytes),
    };
    let cap = 5_000;
    assert_eq!(hold(&[part(3_000)], cap), (vec![], vec![]));
    for bytes in [3_001, 5_000] {
        let (errors, warnings) = hold(&[part(bytes)], cap);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(warnings.len(), 1, "{bytes}");
        assert!(
            warnings[0].contains("bytes, close under its cap of 5,000"),
            "{warnings:?}"
        );
    }
    let (errors, warnings) = hold(&[part(5_001)], cap);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].starts_with("llms/a.md is 5,001 bytes, over its cap of 5,000"),
        "{errors:?}"
    );
}

#[test]
fn an_anchor_is_its_heading_s_words() {
    for (heading, want) in [
        ("## Actions, never keys", "actions-never-keys"),
        ("## The `ctx` *context*", "the-ctx-context"),
        ("## See [the end](https://a.b/c) now", "see-the-end-now"),
        (
            "## When a player's game crashes ##",
            "when-a-player-s-game-crashes",
        ),
        ("## [open](never closed", "open"),
    ] {
        assert_eq!(slug(heading), want, "{heading}");
    }
}

/// The docs search answers with an anchor of its own `slug`: the two agree
/// on every heading of Learn.
#[cfg(feature = "engine")]
#[test]
fn an_anchor_is_the_docs_search_s() {
    use shuyi_cli::contract::docs::corpus;
    let mut count = 0;
    for page in corpus::learn_pages() {
        for heading in corpus::headings(&page.text) {
            count += 1;
            assert_eq!(slug(heading), corpus::slug(heading), "{}", page.path);
        }
    }
    assert!(count > 100, "{count}");
}
