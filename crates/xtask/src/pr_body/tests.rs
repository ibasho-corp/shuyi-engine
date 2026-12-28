use super::*;

/// Facts of a diff that adds ADR-0086 and completes ticket 2303 with
/// `breaking`, the contract at `contract` over `main`'s `base`, and the
/// real gates.
fn facts(contract: u32, base: u32, breaking: &[&str]) -> Facts {
    Facts {
        changed: vec![
            "docs/adr/0086-wide-glyph-sets.md".to_owned(),
            "tickets/done/2303-wide-glyph-sets.md".to_owned(),
            "crates/ui/src/frame.rs".to_owned(),
        ],
        contract: Some(contract),
        base_contract: Some(base),
        completes: vec!["2303".to_owned()],
        breaking: breaking.iter().map(|&line| line.to_owned()).collect(),
        ..Facts::with_gates()
    }
}

/// A clean facts set: no break, the contract unmoved at 62.
fn clean() -> Facts {
    facts(62, 62, &[])
}

/// The `--fast` block `gates` prints for `facts`, each gate passed but
/// `failed`, which failed.
fn block(facts: &Facts, failed: Option<&str>) -> String {
    let mut out = String::from(
        "**Local gates** (`cargo xtask gates --fast`) at `abc123`, 4 changed file(s) \
         against `origin/main` (`def456`).\n\n| Gate | CI job | Result |\n| --- | --- | --- |\n",
    );
    for gate in &facts.fast_gates {
        let result = if Some(gate.as_str()) == failed {
            "**failed** (1 s): `x`"
        } else {
            "passed (1 s)"
        };
        out += &["| ", gate, " | `tickets` | ", result, " |\n"].concat();
    }
    out
}

/// The problems' lines, as `line N` each.
fn lines_named(problems: &[String]) -> Vec<String> {
    problems
        .iter()
        .map(|p| p.split(' ').take(2).collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn a_clean_body_passes() {
    let facts = clean();
    let body = format!(
        "Ticket 2303: the engine half of game#0239.\n\n\
         - ADR-0086 records the choices; it amends ADR-0083 §2.\n\
         - The contract stays 62 (`cargo xtask contract`: no break of a client).\n\n\
         ## Acceptance criteria\n\n\
         - [x] All gates in the `run-gates` skill pass (the fast gates below; CI runs the rest).\n\n\
         Follow-ups: none\nNo break.\nNick input: none.\n\n{}\n\
         Also run: `cargo test -p xtask`.\n\n\
         🤖 Generated with [Claude Code](https://claude.com/claude-code)\n",
        block(&facts, None)
    );
    assert_eq!(check(&body, &facts), Vec::<String>::new());
}

/// #302: "All gates" ticked over three gates, and no block.
#[test]
fn all_gates_over_a_short_list_fails() {
    let body = "Acceptance criteria:\n\
                - [x] A tip with no `how` loads as before.\n\
                - [x] All gates pass: fmt, clippy, `cargo test --workspace`.\n";
    let problems = check(body, &clean());
    assert_eq!(lines_named(&problems), ["line 3"], "{problems:?}");
    assert!(problems[0].contains("\"all gates\""), "{problems:?}");
}

/// The template's criterion passes only over a complete, clean block.
#[test]
fn the_template_criterion_needs_a_complete_clean_block() {
    let facts = clean();
    let tick = "- [x] All gates in the `run-gates` skill pass.\n\n";
    assert_eq!(check(tick, &facts).len(), 1);
    let with_block = format!("{tick}{}", block(&facts, None));
    assert_eq!(check(&with_block, &facts), Vec::<String>::new());
    let failed = format!("{tick}{}", block(&facts, Some("typos")));
    let problems = check(&failed, &facts);
    assert_eq!(lines_named(&problems), ["line 1"], "{problems:?}");
    // A `--list` block says what would run, not what ran.
    let listed = format!(
        "{tick}{}",
        block(&facts, None).replace("gates --fast`)", "gates --fast --list`)")
    );
    assert_eq!(check(&listed, &facts).len(), 1);
    // Quoted in a code span, it is no claim.
    assert_eq!(
        check("It fails on `all gates`.\n", &facts),
        Vec::<String>::new()
    );
    // Said outside a checklist, it fails even over a good block.
    let prose = format!(
        "All gates in the run-gates skill pass.\n\n{}",
        block(&facts, None)
    );
    assert_eq!(check(&prose, &facts).len(), 1);
}

/// A block missing a fast gate fails, naming the gate and the block's
/// line; prose naming every gate passes.
#[test]
fn a_gates_block_missing_a_fast_gate_fails() {
    let facts = clean();
    let full = block(&facts, None);
    let short: String = full
        .lines()
        .filter(|line| !line.starts_with("| siblings |"))
        .flat_map(|line| [line, "\n"])
        .collect();
    let body = format!("Summary.\n\n{short}");
    let problems = check(&body, &facts);
    assert_eq!(lines_named(&problems), ["line 3"], "{problems:?}");
    assert!(problems[0].contains("leaves out siblings"), "{problems:?}");

    let prose = format!(
        "**Local gates** (`cargo xtask gates --fast`) at `x`: {} passed.\n",
        facts.fast_gates.join(", ")
    );
    assert_eq!(check(&prose, &facts), Vec::<String>::new());
    let without = prose.replace("skill loaders, ", "");
    assert!(check(&without, &facts)[0].contains("leaves out skill loaders"));
}

/// A gate the block shows failed, called passed elsewhere, fails.
#[test]
fn a_failed_gate_called_passed_fails() {
    let facts = clean();
    let body = format!(
        "fmt and typos passed locally.\n\n{}",
        block(&facts, Some("typos"))
    );
    let problems = check(&body, &facts);
    assert_eq!(lines_named(&problems), ["line 1"], "{problems:?}");
    assert!(problems[0].contains("`typos`"), "{problems:?}");
    // The block's own prose is a claim too; its rows aren't.
    let prose =
        block(&facts, Some("typos")).replacen("(`def456`).", "(`def456`). typos passed.", 1);
    let problems = check(&prose, &facts);
    assert_eq!(lines_named(&problems), ["line 1"], "{problems:?}");
}

/// #297: contract version 38 where the merge made it 39.
#[test]
fn a_stale_contract_version_fails() {
    let body =
        "## Summary\n\n- `playtest`'s answer: each entrant has `tries`. Contract version 38.\n";
    let problems = check(body, &facts(39, 38, &[]));
    assert_eq!(lines_named(&problems), ["line 3"], "{problems:?}");
    assert!(problems[0].contains("is 39"), "{problems:?}");
    assert_eq!(
        check(&body.replace("38", "39"), &facts(39, 38, &[])),
        Vec::<String>::new()
    );
}

/// The forms a contract version is named in, and the break rule.
#[test]
fn contract_versions_read_every_form() {
    for (line, named) in [
        ("Contract version 38.", vec![38]),
        ("The contract stays at version 62 (no break).", vec![62]),
        ("The contract stays 62.", vec![62]),
        ("- Contract: additive. `VERSION` stays 62.", vec![62]),
        ("This PR keeps `VERSION` at 62 in the contract.", vec![62]),
        ("The contract is version 38.", vec![38]),
        ("the contract is new", vec![]),
        ("raises `contract::VERSION` from 61 to 62", vec![62]),
        ("the contract version 61 → 62", vec![62]),
        ("contract version 38 where the merge made it 39", vec![38]),
        ("`pack::VERSION` 9 and the contract's docs", vec![]),
        ("`VERSION` 9 of the pack", vec![]),
        ("the contract's schemas", vec![]),
    ] {
        assert_eq!(versions_named(&plain(line), "contract"), named, "{line}");
    }
    for (line, named) in [
        ("`pack::VERSION` 9 and the golden rows", vec![9]),
        ("The pack version stays 30.", vec![30]),
        ("- Pack: `VERSION` 31 (a new chunk).", vec![31]),
        ("`VERSION` 62 of the contract, and the pack's docs", vec![]),
        ("Contract version 38.", vec![]),
    ] {
        assert_eq!(versions_named(&plain(line), "pack"), named, "{line}");
    }
    let pack = Facts {
        pack: Some(30),
        ..clean()
    };
    let problems = check("- `pack::VERSION` 29 and every game bakes again.\n", &pack);
    assert!(
        problems[0].contains("`pack::VERSION` is 30"),
        "{problems:?}"
    );
    // An indented fence's info string is code, not a claim.
    let fenced = "  ```contract version 1\nexample\n  ```\n";
    assert_eq!(check(fenced, &facts(62, 62, &[])), Vec::<String>::new());
    // At the head's version, but two past `main`'s.
    let problems = check("Contract version 63.\n", &facts(63, 61, &[]));
    assert!(problems[0].contains("takes 62"), "{problems:?}");
}

/// #283: the body named ADR-0083, which existed, as the PR's, and the
/// diff added ADR-0086.
#[test]
fn the_wrong_own_adr_fails() {
    let body =
        "## Summary\n\n- **Named wide sets.** One look-up.\n- ADR-0083 records the choices.\n";
    let problems = check(body, &clean());
    assert_eq!(lines_named(&problems), ["line 4"], "{problems:?}");
    assert!(problems[0].contains("ADR-0083"), "{problems:?}");
    assert_eq!(
        check(&body.replace("0083", "0086"), &clean()),
        Vec::<String>::new()
    );
}

/// The phrases that make a number the PR's own, and background mentions.
#[test]
fn own_numbers_are_the_marked_ones() {
    for (line, adrs, tickets) in [
        ("- ADR-0194 amends ADR-0092 §2.", vec!["0194"], vec![]),
        ("- **ADR-0195** amends ADR-0039.", vec!["0195"], vec![]),
        ("Docs: ADR-0211 (amends ADR-0210 §3).", vec!["0211"], vec![]),
        (
            "[ADR-0217](docs/adr/0217-x.md) amends ADR-0213 §6",
            vec!["0217"],
            vec![],
        ),
        ("It adds ADR-0088 and ADR-0089.", vec!["0088"], vec![]),
        ("ADR-0086 (new) says how.", vec!["0086"], vec![]),
        ("as ADR-0038 records, a break needs a line", vec![], vec![]),
        ("the layers (ADR-0002) hold", vec![], vec![]),
        ("Writes ticket 3952 (`bug`, MVP).", vec![], vec!["3952"]),
        ("New ticket **3361**: the package.", vec![], vec!["3361"]),
        (
            "New tickets 3775 and 3776, for the pin.",
            vec![],
            vec!["3775", "3776"],
        ),
        (
            "new tickets 3744–3750, the clauses.",
            vec![],
            vec!["3744", "3750"],
        ),
        ("Closes ticket 3291.", vec![], vec!["3291"]),
        ("Wrote 3371 (from the review).", vec![], vec!["3371"]),
        ("the debug.rs files; 3518 also edits", vec![], vec![]),
        (
            "3580's clause on this ticket now says 3580 watches",
            vec![],
            vec![],
        ),
        ("which the move had to pass: engine#2544", vec![], vec![]),
        (
            "2273 answered: its new ticket 3823 will change it",
            vec![],
            vec![],
        ),
        (
            "the one peer that wrote (3459: skills) touches none",
            vec![],
            vec![],
        ),
        ("#939's new ticket 3823 will change it", vec![], vec![]),
    ] {
        let (a, t) = own_in_line(&plain(line), false);
        assert_eq!(
            (a, t),
            (
                adrs.iter()
                    .map(|s: &&str| (*s).to_owned())
                    .collect::<Vec<_>>(),
                tickets
                    .iter()
                    .map(|s: &&str| (*s).to_owned())
                    .collect::<Vec<_>>()
            ),
            "{line}"
        );
    }
    // The first line's `Ticket NNNN` is the ticket the PR completes.
    assert_eq!(own_in_line("Ticket 3955. Pages fails.", true).1, ["3955"]);
    assert_eq!(
        own_in_line("Ticket 3955. Pages fails.", false).1,
        Vec::<String>::new()
    );
    let problems = check("Ticket 3955: pages.\n", &clean());
    assert_eq!(lines_named(&problems), ["line 1"], "{problems:?}");
    assert_eq!(
        check("Ticket 2303: glyphs.\n", &clean()),
        Vec::<String>::new()
    );
}

/// "No break" over a ticket with a `Breaking:` line fails, and so does a
/// `Breaking:` line the notes don't hold.
#[test]
fn a_no_break_claim_over_a_breaking_ticket_fails() {
    let breaking =
        ["Breaking: shuyi-assets: `font::FontAtlasDef`: a struct literal adds `wide_sets`."];
    let facts = facts(62, 62, &breaking);
    let problems = check("Follow-ups: none\n\nNo break.\n", &facts);
    assert_eq!(lines_named(&problems), ["line 3"], "{problems:?}");
    assert!(check("There is no breaking change here.\n", &facts)[0].contains("no break"));
    assert_eq!(check("No breaking API changes.\n", &facts).len(), 1);
    // `Breaking: none` is the same claim, and `nonexistent` isn't `none`.
    assert_eq!(check("Breaking: none, only new items.\n", &facts).len(), 1);
    assert!(!says_none("Breaking: nonexistent: `x`: gone", "Breaking:"));
    // A body's `Breaking: none` names no line of the notes.
    assert_eq!(
        check("Breaking: none, only new items.\n", &clean()),
        Vec::<String>::new()
    );
    // "No `Breaking:` line" and "no breaks" aren't the claim.
    assert_eq!(
        check("Breakage: no breaksies.\n", &facts),
        Vec::<String>::new()
    );

    let body = "## Breaking\n\n\
                - Breaking: shuyi-assets: `font::FontAtlasDef`: a struct literal adds `wide_sets`\n\
                - Breaking: shuyi-assets: `lang::LangInfo`: a struct literal adds `wide_font`.\n";
    let problems = check(body, &facts);
    assert_eq!(lines_named(&problems), ["line 4"], "{problems:?}");
    // A body may shorten the line's end, not change what breaks.
    let short = "Breaking: shuyi-assets: `font::FontAtlasDef`: a struct literal adds `wide_sets` (migration in the notes).\n";
    assert_eq!(check(short, &facts), Vec::<String>::new());
    let wrong = "Breaking: shuyi-ui: `font::FontAtlasDef`: a struct literal adds `wide_sets`.\n";
    assert_eq!(check(wrong, &facts).len(), 1);
    // Over a completed ticket with no `Breaking:` line, both fail.
    assert_eq!(check(body, &clean()).len(), 2);
    // A PR that completes no ticket has no notes to hold its lines to.
    let none = Facts {
        completes: Vec::new(),
        ..clean()
    };
    assert_eq!(check(body, &none), Vec::<String>::new());
}

/// A bare `@word` fails; in backticks or a code block it passes, and an
/// address's `@` is no mention.
#[test]
fn a_bare_mention_fails() {
    let problems = check("Thanks @coderabbitai for the review.\n", &clean());
    assert_eq!(lines_named(&problems), ["line 1"], "{problems:?}");
    assert!(problems[0].contains("`@coderabbitai`"), "{problems:?}");
    for body in [
        "Post `@coderabbitai resume` when it pauses.\n",
        "Run ``a `@x` b`` here.\n",
        "```text\n@coderabbitai resume\n```\n",
        "~~~\n@x\n~~~\n",
        "~~~ text\n~~~ example\n@x\n~~~\n",
        "  ```@x\n  example\n  ```\n",
        "Run `a\n@x b` here.\n",
        "- one `a\n  @x` b\n",
        "> Run `a\n> @someone` here.\n",
        "Run `a\n| @someone` here.\n",
        "| `a |\n| @someone ` |\n",
        "> Run `a\n> #tag @someone` here.\n",
        "Co-Authored-By: Claude <noreply@anthropic.com>\n",
        "`--ops <json | @file.json>`\n",
        "An @ alone, and @-signs.\n",
    ] {
        assert_eq!(check(body, &clean()), Vec::<String>::new(), "{body}");
    }
    // Each list item is a block of its own: no span joins two of them.
    assert_eq!(check("- first `\n- @someone `\n", &clean()).len(), 1);
    // A quote after prose, and a table's next row, start blocks too.
    assert_eq!(check("Run `a\n> @someone ` b\n", &clean()).len(), 1);
    assert_eq!(
        check("| h |\n| --- |\n| `a |\n| @someone ` |\n", &clean()).len(),
        1
    );
    // A table after prose is a table: its rows are apart.
    assert_eq!(
        check("Intro\n| h |\n| --- |\n| `a |\n| @someone ` |\n", &clean()).len(),
        1
    );
    // Inside one quote, its list items are blocks of their own too.
    assert_eq!(check("> - first `\n> - @someone `\n", &clean()).len(), 1);
    for body in ["(@types/node)", "see @x.", "`code` @user `code`"] {
        assert_eq!(check(body, &clean()).len(), 1, "{body}");
    }
}

#[test]
fn options_take_a_file_and_the_revisions() {
    let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        Options::parse(&args(&["-", "--base", "HEAD^1"])),
        Some(Options {
            file: "-".into(),
            base: Some("HEAD^1".into()),
            head: None,
        })
    );
    assert_eq!(Options::parse(&args(&[])), None);
    assert_eq!(Options::parse(&args(&["a", "b"])), None);
    assert_eq!(Options::parse(&args(&["a", "--base"])), None);
    assert_eq!(Options::parse(&args(&["a", "--bad"])), None);
    assert_eq!(Options::parse(&args(&["a", "--pr-branch", "b"])), None);
}

/// `facts` reads a real diff: a scratch repository whose branch adds an
/// ADR, completes a ticket with a `Breaking:` line and moves the contract.
#[test]
fn facts_read_the_diff() {
    let dir = std::env::temp_dir().join(format!("pr-body-facts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let run = |args: &[&str]| {
        let status = Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(status.status.success(), "{args:?}: {status:?}");
    };
    let write = |path: &str, text: &str| {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    run(&["init", "-q", "-b", "main"]);
    let contract = CONTRACT.1;
    write(contract, "pub const VERSION: u32 = 61;\n");
    write(PACK.1, "pub const VERSION: u32 = 30;\n");
    write("tickets/open/2303-x.md", "# 2303 — X\n");
    run(&["add", "-A"]);
    run(&["commit", "-q", "-m", "base"]);
    run(&["switch", "-q", "-c", "t2303-x"]);
    write(contract, "pub const VERSION: u32 = 62;\n");
    write("docs/adr/0086-x.md", "# ADR-0086\n");
    std::fs::remove_file(dir.join("tickets/open/2303-x.md")).unwrap();
    write(
        "tickets/done/2303-x.md",
        "# 2303 — X\n\n## Completion notes\n\n- Breaking: shuyi-ui: `F`: gone.\n\
         Breaking: none of the others.\n",
    );
    run(&["add", "-A"]);
    run(&["commit", "-q", "-m", "work"]);
    let facts = facts_at(&dir, "main", "HEAD");
    let _ = std::fs::remove_dir_all(&dir);
    let facts = facts.unwrap();
    assert_eq!(facts.contract, Some(62));
    assert_eq!(facts.base_contract, Some(61));
    assert_eq!(facts.pack, Some(30));
    assert_eq!(facts.completes, ["2303"]);
    assert_eq!(facts.breaking, ["Breaking: shuyi-ui: `F`: gone."]);
    assert!(facts.changed.contains(&"docs/adr/0086-x.md".to_owned()));
    assert!(!facts.changed.contains(&"tickets/open/2303-x.md".to_owned()));
    assert!(facts.fast_gates.iter().any(|g| g == "fmt"));
}

/// `facts`, under a name the test above can call beside its own `facts`.
fn facts_at(repo: &Path, base: &str, head: &str) -> Result<Facts, String> {
    super::facts(repo, base, head)
}
