use super::*;

/// [`hold`] of a text of `size` under `cap`.
fn held(size: u64, cap: u64, was: Was) -> Verdict {
    let text = Text {
        size,
        cap,
        unit: "bytes",
        over: format!("a.md: {size} bytes, over its cap of {cap}"),
        fix: "Trim it.".to_owned(),
    };
    hold(&text, || was)
}

fn at(size: u64, cap: u64) -> Was {
    Was::At {
        size,
        cap: Some(cap),
    }
}

fn warns(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Warning(_))
}

fn fails(verdict: &Verdict) -> bool {
    matches!(verdict, Verdict::Error(_))
}

#[test]
fn a_text_at_its_cap_is_fine_and_its_base_isnt_asked() {
    let text = Text {
        size: 100,
        cap: 100,
        unit: "bytes",
        over: String::new(),
        fix: String::new(),
    };
    assert_eq!(hold(&text, || panic!("asked")), Verdict::Fine);
}

#[test]
fn a_text_over_its_cap_fails_only_the_branch_that_grew_it() {
    // On `main`, on a branch that left it, and on one that trimmed it.
    assert!(warns(&held(110, 100, Was::NoBase)));
    assert!(warns(&held(110, 100, at(110, 100))));
    assert!(warns(&held(110, 100, at(120, 100))));
    // One byte more, from over the cap, from at it, and a new text.
    assert_eq!(
        held(110, 100, at(109, 100)),
        Verdict::Error(
            "a.md: 110 bytes, over its cap of 100; it was 109 bytes at this branch's base. Trim it."
                .to_owned()
        )
    );
    assert!(fails(&held(101, 100, at(100, 100))));
    assert!(fails(&held(110, 100, Was::At { size: 0, cap: None })));
    // A base that can't be read excuses nothing.
    assert!(fails(&held(110, 100, Was::Unknown)));
}

#[test]
fn a_text_over_a_cap_the_branch_moved_fails() {
    // Lowered under the text, even one it trimmed; and raised too little.
    assert!(fails(&held(110, 100, at(110, 120))));
    assert!(fails(&held(110, 100, at(115, 120))));
    assert!(fails(&held(110, 100, at(110, 90))));
    // A row added for a text already over it.
    assert!(fails(&held(
        110,
        100,
        Was::At {
            size: 110,
            cap: None
        }
    )));
    // Trimmed, and its cap raised part of the way: trimming is never refused.
    assert!(warns(&held(110, 100, at(120, 90))));
}

/// The errors of a row raised from `was` to `now`, its line's comments as
/// `text` and `base` have them.
fn raised(base: &str, text: &str, was: u64, now: u64) -> Vec<String> {
    let cap = Cap {
        name: "a.md".to_owned(),
        line: "page: \"a.md\"".to_owned(),
        was: Some(was),
        now,
    };
    raises("budget.ron", text, base, &[cap])
}

#[test]
fn a_raise_needs_a_comment_line_the_base_lacks() {
    let old = "[\n  // Why once.\n  (page: \"a.md\"),\n]";
    let bare = "[\n  (page: \"a.md\"),\n]";
    let more = "[\n  // Why once.\n  // Why again.\n  (page: \"a.md\"),\n]";
    let end = "[\n  // Why once.\n  (page: \"a.md\"), // Why again.\n]";
    let error = "budget.ron: `a.md` is raised from 100 to 160 with no new `//` comment line on \
                 its row saying why the text can't go elsewhere";
    assert_eq!(raised(old, old, 100, 160), [error]);
    assert_eq!(raised(bare, bare, 100, 160), [error]);
    // A line taken away, or an empty one added, is no reason.
    assert_eq!(raised(old, bare, 100, 160), [error]);
    let empty = old.replace("  (page", "  //\n  (page");
    assert_eq!(raised(old, &empty, 100, 160), [error]);
    for said in [more, end] {
        assert_eq!(raised(old, said, 100, 160), Vec::<String>::new(), "{said}");
    }
    assert_eq!(raised(bare, old, 100, 160), Vec::<String>::new());
    // A cap kept or lowered needs none.
    assert_eq!(raised(old, old, 100, 100), Vec::<String>::new());
    assert_eq!(raised(old, old, 100, 90), Vec::<String>::new());
}

#[test]
fn a_comment_is_the_lines_right_above_a_row_and_its_end() {
    let text = "// The page: \"a.md\" is held.\n\n// Another row's.\n(page: \"b.md\"),\n// One.\n// Two.\n(page: \"a.md\", by: \"https://x\"), // Three.\n// The next row's.\n";
    assert_eq!(
        comment(text, "page: \"a.md\""),
        ["One.", "Two.", "Three."].into()
    );
    assert!(comment(text, "page: \"c.md\"").is_empty());
}
