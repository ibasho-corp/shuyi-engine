use super::*;

/// A `SKILL.md` named `name`, with `description`, metadata lines (each
/// `key: value`, indented here) and `body`.
fn skill_md(name: &str, description: &str, metadata: &str, body: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: {description}\nlicense: MIT OR Apache-2.0\nmetadata:\n{metadata}---\n\n{body}"
    )
}

const GOOD: &str = "Use when making one. Starts a game. Not for an engine change.";

#[test]
fn the_sentence_games_files_hold_when_examples_were_left_out_is_pinned() {
    // Games' `SKILL.md` files hold it: a new wording must still find the
    // old one, and is a `Behaviour:` line.
    assert_eq!(
        WITHOUT_EXAMPLES,
        "This game was made without the skills' worked examples (`shuyi new --no-examples`)"
    );
}

/// A skill named `name` with `files` (path, text).
fn skill(name: &str, files: &[(&str, &str)]) -> Skill {
    Skill {
        name: name.to_owned(),
        files: files
            .iter()
            .map(|(p, t)| ((*p).to_owned(), t.as_bytes().to_vec()))
            .collect(),
    }
}

/// A skill named `name` that passes, with `body`, and its example.
fn good(name: &str, body: &str) -> Skill {
    let md = skill_md(name, GOOD, "  version: \"1.0\"\n", body);
    skill(
        name,
        &[
            (FILE, &md),
            (EXAMPLE, "Example(template: \"grid\", steps: [])"),
        ],
    )
}

fn pack(skills: Vec<Skill>) -> Pack {
    Pack::new(skills)
}

#[test]
fn a_pack_is_its_skills_as_given_and_no_other_folder() {
    let skills = vec![skill("shuyi-test", &[]), skill("shuyi-gates", &[])];
    let pack = Pack::new(skills.clone());
    assert_eq!(pack.skills, skills);
    assert_eq!(pack.not_skills, Vec::<String>::new());
}

/// What `check` finds in `pack` that fails, as lines: [`found`]'s but
/// its warnings.
fn failures(pack: &Pack) -> Vec<String> {
    found(pack, None)
        .into_iter()
        .filter(|p| !p.contains(": warning: "))
        .collect()
}

/// What `check` finds in `pack`, as lines, against this `shuyi`'s
/// commands and the open tickets `open`.
fn found(pack: &Pack, open: Option<&[&str]>) -> Vec<String> {
    let mut against = Against::this_shuyi(None).unwrap();
    against.open_tickets = open.map(|ids| ids.iter().map(|id| (*id).to_owned()).collect());
    check(pack, &against)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn frontmatter_reads_the_open_formats_keys() {
    let text = skill_md(
        "shuyi-gates",
        GOOD,
        "  version: \"1.2\"\n  waits_for: \"1119, 1120 1122\"\n",
        "# Body\n",
    );
    let (frontmatter, body) = Frontmatter::parse(&text).unwrap();
    assert_eq!(frontmatter.name, "shuyi-gates");
    assert_eq!(frontmatter.license.as_deref(), Some("MIT OR Apache-2.0"));
    assert_eq!(frontmatter.metadata["version"], "1.2");
    assert_eq!(frontmatter.waits_for(), ["1119", "1120", "1122"]);
    assert_eq!(body, 9);
    assert_eq!(text.lines().nth(body - 1), Some(""));
    assert_eq!(Frontmatter::default().waits_for(), Vec::<String>::new());
}

#[test]
fn frontmatter_that_doesnt_read_says_why() {
    let no_start = Frontmatter::parse("name: x\n---\n").unwrap_err();
    assert!(no_start.contains("starts with no `---`"), "{no_start}");
    let no_end = Frontmatter::parse("---\nname: x\ndescription: y\n").unwrap_err();
    assert!(no_end.contains("no closing `---`"), "{no_end}");
    let unknown =
        Frontmatter::parse("---\nname: x\ndescription: y\nversion: 1\n---\n").unwrap_err();
    assert!(unknown.contains("unknown field `version`"), "{unknown}");
    let nested = Frontmatter::parse(
        "---\nname: x\ndescription: y\nmetadata:\n  version:\n    major: 1\n---\n",
    )
    .unwrap_err();
    assert!(nested.contains("each metadata value a string"), "{nested}");
    // A file that ends on its closing line reads too.
    assert!(Frontmatter::parse("---\nname: x\ndescription: y\n---").is_ok());
}

#[test]
fn a_good_pack_has_no_problem() {
    let body = "# Gates\n\nRun `cargo shuyi lint` and `shuyi check --json`, then the MCP \
                `start` tool. See [the other](../shuyi-test/SKILL.md#steps), \
                [a page](references/more.md) and [the web](https://example.com). Fix \
                `SH2103` and SH0001.\n\n```bash\ncargo shuyi run --script \"Enter\" --frames 2\n\
                cargo run -p shuyi-cli -- new demo\n```\n";
    let mut gates = good("shuyi-gates", body);
    gates.files.insert(
        "references/more.md".to_owned(),
        b"More: `shuyi explain SH1002`.\n".to_vec(),
    );
    let pack = pack(vec![gates, good("shuyi-test", "# Test\n")]);
    assert_eq!(found(&pack, Some(&[])), Vec::<String>::new());
}

#[test]
fn the_frontmatter_needs_its_name_when_and_when_not_and_a_version() {
    let md = skill_md("other", "Starts a game.", "  author: me\n", "");
    let pack = pack(vec![skill("shuyi-new", &[(FILE, &md), (EXAMPLE, "")])]);
    assert_eq!(
        found(&pack, None),
        [
            "shuyi-new/SKILL.md:1: name: `other` is not its folder's name, `shuyi-new`",
            "shuyi-new/SKILL.md:1: description: say when to use it, in a sentence starting `Use …`",
            "shuyi-new/SKILL.md:1: description: say when not to use it, in a sentence starting \
             `Not …`",
            "shuyi-new/SKILL.md:1: metadata.version: give the skill a version, a string of \
             numbers and dots (\"1.0\")",
            "shuyi-new/SKILL.md:1: warning: description: open with `Use when …`, then one \
             clause of what it covers, then `Not for …`: a harness that cuts a long \
             description keeps its start",
        ]
    );
    let md = skill_md("Bad--Name", GOOD, "  version: \"v1\"\n", "");
    let pack = self::pack(vec![skill("Bad--Name", &[(FILE, &md), (EXAMPLE, "")])]);
    let problems = found(&pack, None);
    assert!(
        problems[0].ends_with(
            "name: `Bad--Name`: lowercase letters and digits in words joined by single `-`"
        ),
        "{problems:?}"
    );
    assert!(problems[1].contains("metadata.version"), "{problems:?}");
    let broken = skill("shuyi-x", &[(FILE, "no frontmatter"), (EXAMPLE, "")]);
    assert_eq!(
        found(&self::pack(vec![broken]), None),
        ["shuyi-x/SKILL.md:1: the file starts with no `---` line before its frontmatter"]
    );
}

#[test]
fn a_command_that_shuyi_lacks_is_named_with_its_line() {
    let body = "Read a kind's shape with `shuyi kinds palette --json`.\n\n```bash\ncargo shuyi soak\n\
                cargo shuyi frame-png a.png\n```\n\nThe shuyi way, in prose: shuyi soak.\n\
                `shuyi::prelude` and `shuyi-net` and `cargo shuyi <op>` are no commands.\n";
    let pack = pack(vec![good("shuyi-test", body)]);
    assert_eq!(
        found(&pack, None),
        [
            "shuyi-test/SKILL.md:9: `shuyi kinds`: no such command (`shuyi` alone lists them)",
            "shuyi-test/SKILL.md:12: `shuyi soak`: no such command (`shuyi` alone lists them)",
        ]
    );
}

#[test]
fn a_link_must_name_a_file_of_the_pack_and_never_main() {
    let body = "[gone](references/gone.md), [out](../../docs/contract.md), \
                [root](/AGENTS.md), [skill](../shuyi-gone/SKILL.md), [folder](references/), \
                [main](https://github.com/ibasho-corp/shuyi-engine/blob/main/AGENTS.md) and \
                <https://github.com/ibasho-corp/shuyi-engine/tree/main/docs>; the repository, \
                https://github.com/ibasho-corp/shuyi-engine, is fine. `[code](nope.md)` too.\n";
    let mut skill = good("shuyi-test", body);
    skill.files.insert(
        "references/a.md".to_owned(),
        b"[up](../SKILL.md) [me](a.md)\n".to_vec(),
    );
    let problems = found(&pack(vec![skill]), None);
    let main = "a fixed page on the engine's `main`: send the agent to the project's \
                `AGENTS.md`, which names the engine's docs at the version the game builds with";
    assert_eq!(
        problems,
        [
            "shuyi-test/SKILL.md:9: references/gone.md: no such file in the skill pack".to_owned(),
            "shuyi-test/SKILL.md:9: ../../docs/contract.md: the link leaves the skill pack, which \
             is all a game gets: link a file of the pack, or name the file in words"
                .to_owned(),
            "shuyi-test/SKILL.md:9: /AGENTS.md: a link from the root: give it from the file's \
             folder"
                .to_owned(),
            "shuyi-test/SKILL.md:9: ../shuyi-gone/SKILL.md: no such file in the skill pack"
                .to_owned(),
            format!(
                "shuyi-test/SKILL.md:9: https://github.com/ibasho-corp/shuyi-engine/blob/main/AGENTS.md: {main}"
            ),
            format!(
                "shuyi-test/SKILL.md:9: https://github.com/ibasho-corp/shuyi-engine/tree/main/docs: {main}"
            ),
        ]
    );
}

#[test]
fn a_skill_too_long_says_so() {
    let body = "line\n".repeat(MAX_LINES);
    let long = "x".repeat(MAX_DESCRIPTION);
    let md = skill_md(
        "shuyi-long",
        &format!("{GOOD} {long}"),
        "  version: \"1\"\n",
        &body,
    );
    let pack = pack(vec![skill("shuyi-long", &[(FILE, &md), (EXAMPLE, "")])]);
    let problems = found(&pack, None);
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(
        problems[0].contains("description: 1086 characters, over 1024"),
        "{problems:?}"
    );
    assert!(
        problems[1].contains(": warning: description: 1086 characters, over 350"),
        "{problems:?}"
    );
    assert!(
        problems[2].starts_with("shuyi-long/SKILL.md: 508 lines, over 500: move the detail"),
        "{problems:?}"
    );
}

#[test]
fn a_skill_that_waits_names_open_tickets_and_one_that_doesnt_has_an_example() {
    let waits = skill_md(
        "shuyi-net",
        GOOD,
        "  version: \"1.0\"\n  waits_for: \"1140 2529\"\n",
        "",
    );
    let none = skill_md("shuyi-test", GOOD, "  version: \"1.0\"\n", "");
    let pack = pack(vec![
        skill("shuyi-net", &[(FILE, &waits)]),
        skill("shuyi-test", &[(FILE, &none)]),
    ]);
    assert_eq!(
        found(&pack, Some(&["1140"])),
        [
            "shuyi-net/SKILL.md:1: waits_for: 2529 is no open ticket: if it is done, take its id \
             out, and write the skill's worked example once nothing is left",
            "shuyi-test/SKILL.md: no worked example (example.ron): a skill of the engine's pack \
             that waits for nothing has one",
        ]
    );
    // Without the tickets, only the example is checked.
    assert_eq!(found(&pack, None).len(), 1);
}

#[test]
fn only_a_skill_of_the_engines_pack_needs_a_worked_example() {
    let md = |name: &str, description: &str| {
        skill_md(name, description, "  version: \"1.0\"\n", "# Skill\n")
    };
    let gates = md("shuyi-gates", GOOD);
    assert_eq!(
        found(&pack(vec![skill("shuyi-gates", &[(FILE, &gates)])]), None),
        [
            "shuyi-gates/SKILL.md: no worked example (example.ron): a skill of the engine's pack \
             that waits for nothing has one"
        ]
    );
    // A project's own skill needs none, and keeps every other rule.
    let own = md("level-design", GOOD);
    assert_eq!(
        found(&pack(vec![skill("level-design", &[(FILE, &own)])]), None),
        Vec::<String>::new()
    );
    let own = md("level-design", "Use when making a level. Lays one out.");
    assert_eq!(
        found(&pack(vec![skill("level-design", &[(FILE, &own)])]), None),
        [
            "level-design/SKILL.md:1: description: say when not to use it, in a sentence \
             starting `Not …`"
        ]
    );
    // What it waits for is still checked against the open tickets.
    let waits = skill_md(
        "level-design",
        GOOD,
        "  version: \"1.0\"\n  waits_for: \"2529\"\n",
        "",
    );
    assert_eq!(
        found(
            &pack(vec![skill("level-design", &[(FILE, &waits)])]),
            Some(&[])
        ),
        [
            "level-design/SKILL.md:1: waits_for: 2529 is no open ticket: if it is done, take its \
             id out, and write the skill's worked example once nothing is left"
        ]
    );
}

#[test]
fn a_problem_code_must_be_in_the_table() {
    let mut skill = good(
        "shuyi-test",
        "Branch on `SH2103`, never on SH9999 or SH12345.\n",
    );
    skill.files.insert(
        EXAMPLE.to_owned(),
        b"Example(steps: [Shuyi(args: [\"lint\"], expect: [Is(\"/code\", \"SH0999\")])])".to_vec(),
    );
    assert_eq!(
        found(&pack(vec![skill]), None),
        [
            "shuyi-test/SKILL.md:9: SH9999 is no problem code: `shuyi explain` lists them",
            "shuyi-test/example.ron:1: SH0999 is no problem code: `shuyi explain` lists them",
        ]
    );
}

#[test]
fn a_folder_without_a_skill_is_named() {
    let pack = Pack {
        skills: Vec::new(),
        not_skills: vec!["notes".to_owned()],
    };
    assert_eq!(
        found(&pack, None),
        ["notes/: a folder of the pack with no SKILL.md: every skill has one"]
    );
}

#[test]
fn a_pack_reads_its_folders_and_leaves_files_beside_them() {
    let dir = std::env::temp_dir().join(format!("shuyi-skills-read-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("shuyi-b/references")).unwrap();
    fs::create_dir_all(dir.join("shuyi-a")).unwrap();
    fs::create_dir_all(dir.join("notes")).unwrap();
    fs::write(dir.join("README.md"), "# The pack\n").unwrap();
    fs::write(dir.join("shuyi-b/SKILL.md"), "b").unwrap();
    fs::write(dir.join("shuyi-b/references/more.md"), "more").unwrap();
    fs::write(dir.join("shuyi-a/SKILL.md"), "a").unwrap();
    fs::write(dir.join("notes/todo.txt"), "x").unwrap();
    let pack = Pack::read(&dir).unwrap();
    let names: Vec<&str> = pack.skills.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["shuyi-a", "shuyi-b"]);
    assert_eq!(pack.not_skills, ["notes"]);
    let b = pack.skill("shuyi-b").unwrap();
    assert_eq!(
        b.files.keys().collect::<Vec<_>>(),
        ["SKILL.md", "references/more.md"]
    );
    assert!(!b.has_example());
    assert_eq!(Pack::read(&dir.join("nope")), Ok(Pack::default()));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_code_span_that_wraps_is_still_code_and_a_lone_backtick_ends_with_its_paragraph() {
    let body = "Run `cargo shuyi\nsoak --json` here, then a lone ` backtick.\n\n\
                Prose again: shuyi soak, and [a link](gone.md).\n";
    let problems = found(&pack(vec![good("shuyi-test", body)]), None);
    assert_eq!(
        problems,
        [
            "shuyi-test/SKILL.md:9: `shuyi soak`: no such command (`shuyi` alone lists them)",
            "shuyi-test/SKILL.md:12: gone.md: no such file in the skill pack",
        ]
    );
}

#[test]
fn a_command_ends_at_its_punctuation_and_a_code_stands_on_its_own() {
    let body = "Run `cargo shuyi lint;` and `shuyi frame_png,` then `shuyi run.`\n\
                SH9999 starts a line; ASH9998 and SH99971 are no codes.\n";
    assert_eq!(
        found(&pack(vec![good("shuyi-test", body)]), None),
        ["shuyi-test/SKILL.md:10: SH9999 is no problem code: `shuyi explain` lists them"]
    );
}

#[test]
fn a_retired_code_is_named_and_a_live_one_is_not() {
    let live = codes::entry("SH2103").copied().unwrap();
    let retired = codes::Entry {
        retired: true,
        ..live
    };
    assert_eq!(code_problem("SH2103", Some(&live)), None);
    assert_eq!(
        code_problem("SH2103", Some(&retired)).as_deref(),
        Some("SH2103 is retired: no error gives it any more")
    );
    assert_eq!(
        code_problem("SH9999", None).as_deref(),
        Some("SH9999 is no problem code: `shuyi explain` lists them")
    );
}

#[test]
fn the_line_cap_holds_for_the_copy_a_game_made_without_examples_gets() {
    // Eight lines of frontmatter and a blank one, then the body: the
    // copy without the worked example is two lines longer (ticket 3995).
    let at = |lines: usize| {
        let md = skill_md(
            "shuyi-capped",
            GOOD,
            "  version: \"1.0\"\n",
            &"line\n".repeat(lines - 8),
        );
        assert_eq!(md.lines().count(), lines);
        let with_example = skill("shuyi-capped", &[(FILE, &md), (EXAMPLE, "")]);
        assert_eq!(
            with_example
                .without_examples()
                .text()
                .unwrap()
                .lines()
                .count(),
            lines + 2
        );
        failures(&pack(vec![with_example]))
    };
    assert_eq!(at(MAX_LINES - 2), Vec::<String>::new());
    let problems = at(MAX_LINES);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with(
            "shuyi-capped/SKILL.md: 500 lines, and 502 in the copy a game made without the \
             worked examples gets (`shuyi new --no-examples`), over 500: move the detail"
        ),
        "{problems:?}"
    );
}

#[test]
fn each_length_at_its_limit_passes_and_one_more_fails() {
    let name = format!("shuyi-{}", "a".repeat(MAX_NAME - 6));
    let description = format!("{GOOD} {}", "x".repeat(MAX_DESCRIPTION - GOOD.len() - 1));
    // Eight lines of frontmatter and a blank one, then the body.
    let body = "line\n".repeat(MAX_LINES - 8);
    let md = skill_md(&name, &description, "  version: \"1.0\"\n", &body);
    assert_eq!(md.lines().count(), MAX_LINES);
    // No worked example: a game's copy is the pack's file as it is.
    let at_limit = skill(&name, &[(FILE, &md)]);
    assert_eq!(failures(&pack(vec![at_limit])), Vec::<String>::new());
    let longer = format!("{name}a");
    let md = skill_md(
        &longer,
        &format!("{description}x"),
        "  version: \"1.0\"\n",
        &format!("{body}line\n"),
    );
    let problems = failures(&pack(vec![skill(&longer, &[(FILE, &md)])]));
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(
        problems[0].ends_with("name: longer than 64 characters"),
        "{problems:?}"
    );
    assert!(
        problems[1].ends_with("description: 1025 characters, over 1024"),
        "{problems:?}"
    );
    assert!(
        problems[2].contains(": 501 lines, over 500"),
        "{problems:?}"
    );
    let compatibility = |length: usize| {
        let md = format!(
            "---\nname: shuyi-c\ndescription: {GOOD}\ncompatibility: {}\nmetadata:\n  version: \"1\"\n---\n",
            "c".repeat(length)
        );
        found(
            &pack(vec![skill("shuyi-c", &[(FILE, &md), (EXAMPLE, "")])]),
            None,
        )
    };
    assert_eq!(compatibility(1), Vec::<String>::new());
    assert_eq!(compatibility(MAX_COMPATIBILITY), Vec::<String>::new());
    assert_eq!(
        compatibility(MAX_COMPATIBILITY + 1),
        ["shuyi-c/SKILL.md:1: compatibility: longer than 500 characters"]
    );
}

/// What `check` finds in a pack of one skill described by `description`,
/// as the engine's own pack (`engine_pack`) or a game's.
fn found_described(description: &str, engine_pack: bool) -> Vec<String> {
    let md = skill_md("shuyi-d", description, "  version: \"1.0\"\n", "");
    let pack = pack(vec![skill("shuyi-d", &[(FILE, &md), (EXAMPLE, "")])]);
    let mut against = Against::this_shuyi(None).unwrap();
    against.engine_pack = engine_pack;
    check(&pack, &against)
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn a_description_opens_with_when_and_is_short_in_the_engines_pack_and_warns_in_a_games() {
    let opens = "shuyi-d/SKILL.md:1: description: open with `Use when …`, then one clause of \
                 what it covers, then `Not for …`: a harness that cuts a long description keeps \
                 its start";
    // An inventory first, then when: the harness's list cuts the when.
    let inventory = "Starts a game, with its tools and gates. Use when making one. Not for an \
                     engine change.";
    assert_eq!(found_described(inventory, true), [opens]);
    assert_eq!(
        found_described(inventory, false),
        [opens.replacen(": description", ": warning: description", 1)]
    );
    // At the limit, it passes; one more, it fails in the engine's pack and
    // warns in a game's.
    let at_limit = format!("{GOOD} {}", "x".repeat(SHORT_DESCRIPTION - GOOD.len() - 1));
    assert_eq!(at_limit.chars().count(), SHORT_DESCRIPTION);
    assert_eq!(found_described(&at_limit, true), Vec::<String>::new());
    assert_eq!(found_described(&at_limit, false), Vec::<String>::new());
    let long = format!("{at_limit}x");
    let over = "shuyi-d/SKILL.md:1: description: 351 characters, over 350: move the inventory \
                into the body";
    assert_eq!(found_described(&long, true), [over]);
    assert_eq!(
        found_described(&long, false),
        [over.replacen(": description", ": warning: description", 1)]
    );
    // A warning fails nothing: the problem says so.
    let md = skill_md("shuyi-d", inventory, "  version: \"1.0\"\n", "");
    let pack = pack(vec![skill("shuyi-d", &[(FILE, &md), (EXAMPLE, "")])]);
    let against = Against::this_shuyi(None).unwrap();
    assert!(check(&pack, &against).iter().all(|p| p.warning));
}

#[test]
fn a_pack_is_in_name_order_and_reads_a_skills_frontmatter() {
    let mut pack = Pack::default();
    for name in ["shuyi-b", "notes-z", "shuyi-a", "notes-a"] {
        let mut files = BTreeMap::new();
        if name.starts_with("shuyi") {
            files.insert(
                FILE.to_owned(),
                skill_md(name, GOOD, "  version: \"1\"\n", "").into_bytes(),
            );
        }
        pack.add(name.to_owned(), files);
    }
    pack.sort();
    let names: Vec<&str> = pack.skills.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["shuyi-a", "shuyi-b"]);
    assert_eq!(pack.not_skills, ["notes-a", "notes-z"]);
    assert_eq!(pack.skills[0].frontmatter().unwrap().name, "shuyi-a");
    assert_eq!(
        skill("shuyi-x", &[]).frontmatter(),
        Err("no SKILL.md".to_owned())
    );
}

#[test]
fn only_examples_are_examples() {
    for path in [
        "example.ron",
        "example-follow.ron",
        "example/bots.rs",
        "example/a/b.ron",
    ] {
        assert!(is_example(path), "{path}");
    }
    for path in [
        "SKILL.md",
        "references/example.ron",
        "examples.ron",
        "example-follow.md",
        "references/example-x.ron",
    ] {
        assert!(!is_example(path), "{path}");
    }
}

#[test]
fn a_skill_without_its_examples_keeps_the_rest_unlinks_them_and_says_where_they_are() {
    let body = "Run [`example.ron`](example.ron) and [the bots](example/bots.rs#L3).\n\
                Read [more](references/more.md), and [`example-x.ron`](./example-x.ron).\n";
    let md = skill_md("shuyi-gates", GOOD, "  version: \"1.0\"\n", body);
    let full = skill(
        "shuyi-gates",
        &[
            (FILE, &md),
            (EXAMPLE, "Example()"),
            ("example-x.ron", "Example()"),
            ("example/bots.rs", "fn main() {}\n"),
            (
                "references/more.md",
                "See [the example](../example.ron) and [this](../SKILL.md).\n",
            ),
        ],
    );
    let lean = full.without_examples();
    let paths: Vec<&str> = lean.files.keys().map(String::as_str).collect();
    assert_eq!(paths, [FILE, "references/more.md"]);
    let text = lean.text().unwrap();
    assert!(
        text.contains(
            "Run `example.ron` and the bots.\nRead [more](references/more.md), and \
             `example-x.ron`.\n"
        ),
        "{text}"
    );
    assert!(
        text.ends_with(&format!(
            "\n\n{WITHOUT_EXAMPLES}: this skill's are in the engine's repository, in \
             `skills/shuyi-gates/`, at the version the game builds with.\n"
        )),
        "{text}"
    );
    assert!(lean.left_out_examples() && !full.left_out_examples());
    assert_eq!(
        String::from_utf8_lossy(&lean.files["references/more.md"]),
        "See the example and [this](../SKILL.md).\n"
    );
    // It passes the checks, which ask no example of it now; without the
    // sentence, its example is missing again.
    assert_eq!(found(&pack(vec![lean.clone()]), None), Vec::<String>::new());
    let mut bare = lean.clone();
    bare.files.insert(FILE.to_owned(), md.into_bytes());
    // The missing example, and the three links to the examples.
    assert_eq!(found(&pack(vec![bare]), None).len(), 4);
    // A skill with no example is copied as it is.
    let none = skill("shuyi-gates", &[(FILE, "Run [it](example.ron).\n")]);
    assert_eq!(none.without_examples(), none);
}
