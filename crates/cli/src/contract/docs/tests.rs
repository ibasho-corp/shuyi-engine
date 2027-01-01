use proptest::prelude::*;

use super::corpus::Chunk;
use super::*;

fn asked(query: &str) -> DocsOutput {
    let answer = docs(&DocsInput::new(query));
    assert!(answer.ok, "{answer:?}");
    answer.result.unwrap()
}

fn with_limit(query: &str, limit: u32) -> usize {
    let mut input = DocsInput::new(query);
    input.limit = Some(limit);
    docs(&input).result.unwrap().hits.len()
}

#[test]
fn play_a_sound_names_the_page_that_says_how() {
    let output = asked("play a sound");
    let row = output
        .how
        .iter()
        .find(|row| row.ask == "play a sound")
        .unwrap_or_else(|| panic!("{output:?}"));
    assert_eq!(row.path, "skills/shuyi-new-game/SKILL.md");
    assert_eq!(row.anchor.as_deref(), Some("sounds"));
    let section = target(&row.go, &Index::embedded().chunks).unwrap();
    assert!(section.text.contains("play_sound("), "{}", section.text);
    assert_ne!(output.hits.len(), 0);
    let made = asked("make a sound effect").how;
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0].go, "skill/shuyi-new-game#sounds");
    let music = asked("play music").how;
    assert!(
        music[0]
            .url
            .as_deref()
            .unwrap()
            .ends_with("/learn/book/games-and-screens/index.md")
    );
}

/// A row of the tests' own table.
fn row(ask: &[&str], go: &str, note: Option<&str>) -> Row {
    Row {
        ask: ask.iter().map(|phrase| (*phrase).to_owned()).collect(),
        go: go.to_owned(),
        note: note.map(str::to_owned),
    }
}

#[test]
fn the_row_with_the_most_words_is_first_and_three_are_answered() {
    let actions = "learn/book/actions.md";
    let rows = [
        row(&["sound"], actions, None),
        row(&["sound", "play a loud sound"], actions, Some("Not yet.")),
        row(&["play sound"], actions, None),
        row(&["loud sound"], actions, None),
        row(&["play a drum"], actions, None),
    ];
    let input = DocsInput::new("how do I play loud sounds");
    let output = search(&input, Index::embedded(), &rows).result.unwrap();
    let asks: Vec<&str> = output.how.iter().map(|row| row.ask.as_str()).collect();
    assert_eq!(asks, ["play a loud sound", "play sound", "loud sound"]);
    assert_eq!(output.how[0].note.as_deref(), Some("Not yet."));
    assert!(
        text(&output).starts_with(
            "how do I play a loud sound: learn/book/actions.md\n  Not yet.\nhow do I play sound: "
        ),
        "{}",
        text(&output)
    );
    // Three are counted of the kinds asked for.
    let mut skills = rows.to_vec();
    skills.push(row(&["sound"], "skill/shuyi-input", None));
    let mut input = input;
    input.kinds = Some(vec![HitKind::Skill]);
    let output = search(&input, Index::embedded(), &skills).result.unwrap();
    assert_eq!(output.how.len(), 1, "{:?}", output.how);
}

#[test]
fn a_job_the_engine_cant_do_yet_says_so_and_names_no_ticket() {
    let gravity = asked("gravity").how;
    let note = gravity[0].note.as_deref().unwrap();
    assert!(note.contains("yet"), "{note}");
    for row in rows() {
        let note = row.note.unwrap_or_default();
        assert!(!note.contains("ticket"), "{}: {note}", row.go);
        assert!(
            !note.contains(|c: char| c.is_ascii_digit() && !note.contains("3D")),
            "{note}"
        );
    }
}

#[test]
fn a_planned_guide_is_found_with_its_status() {
    let output = asked("isometric");
    let hit = &output.hits[0];
    assert_eq!(hit.kind, HitKind::Guide);
    assert_eq!(hit.path, "docs/guides/isometric.md");
    assert_eq!(hit.title, "Isometric (planned)");
    let mut input = DocsInput::new("isometric");
    input.kinds = Some(vec![HitKind::Guide]);
    let guides = docs(&input).result.unwrap().hits;
    assert!(guides.len() > 1 && guides.iter().all(|hit| hit.kind == HitKind::Guide));
}

#[test]
fn a_weak_best_match_says_which_words_it_lacks() {
    let index = small_index();
    let limits = |query: &str| search(&DocsInput::new(query), &index, &[]).limits;
    assert_eq!(limits("sound"), Vec::<String>::new());
    assert_eq!(
        limits("sound of a zzz statuses, zzz"),
        ["a weak match: the best hit has no `zzz`, no `statuses`; try other words"]
    );
    assert_eq!(limits("zzz"), [NOTHING]);
    // A row that names the job is no weak match.
    let rows = [row(&["qqq"], "learn/p1.md", None)];
    let mut chunks = index.chunks.clone();
    chunks[0].path = format!("{}/p1.md", corpus::LEARN_ROOT);
    let answer = search(&DocsInput::new("sound zzz qqq"), &Index::new(chunks), &rows);
    assert_eq!(answer.result.unwrap().how.len(), 1);
    assert_eq!(answer.limits, Vec::<String>::new());
}

#[test]
fn a_problem_codes_page_is_first_for_its_code_and_its_words_alone() {
    let first = |query: &str| asked(query).hits[0].path.clone();
    for entry in super::codes::TABLE {
        let page = format!("crates/cli/errors/{}.md", entry.code.0);
        assert_eq!(first(entry.code.0), page);
        // The line an error is printed with: its code, then its title.
        let printed = format!("{}: {}", entry.code.0, entry.title);
        assert_eq!(first(&printed), page, "{printed}");
    }
    let pause = "In play, the pause steps don't open the pause screen";
    assert_eq!(first(pause), "crates/cli/errors/SH2203.md");
    for query in ["pause menu", "title screen", "score", "move the player"] {
        let kinds: Vec<HitKind> = asked(query).hits.iter().map(|hit| hit.kind).collect();
        assert!(!kinds.contains(&HitKind::Code), "`{query}`: {kinds:?}");
    }
    // Asked for alone, they are still found.
    let mut input = DocsInput::new("pause menu");
    input.kinds = Some(vec![HitKind::Code]);
    assert_ne!(docs(&input).result.unwrap().hits, []);
}

#[test]
fn a_name_is_found_in_the_code_it_is_in() {
    let output = asked("add_sprite");
    assert!(
        output
            .hits
            .iter()
            .any(|hit| hit.excerpt.contains("add_sprite")),
        "{:#?}",
        output.hits
    );
}

#[test]
fn a_problem_code_finds_its_page() {
    let output = asked("SH2003");
    assert!(
        output
            .hits
            .iter()
            .any(|hit| hit.kind == HitKind::Code && hit.path == "crates/cli/errors/SH2003.md"),
        "{:#?}",
        output.hits
    );
}

#[test]
fn an_empty_query_or_one_of_common_words_is_a_wrong_argument() {
    for query in ["", "   ", "the a of", "how do I"] {
        let answer = docs(&DocsInput::new(query));
        assert!(!answer.ok);
        assert_eq!(answer.code.as_deref(), Some("SH0001"), "{query:?}");
        assert_eq!(answer.exit_code(), 2);
    }
    let said = docs(&DocsInput::new("the")).error.unwrap();
    assert!(said.contains("only common words"), "{said}");
}

#[test]
fn nothing_matched_passes_with_a_limit_line() {
    let answer = docs(&DocsInput::new("zzzqqq"));
    assert!(answer.ok);
    let output = answer.result.as_ref().unwrap();
    assert!(output.hits.is_empty() && output.how.is_empty());
    assert_eq!(answer.limits, [NOTHING]);
}

#[test]
fn the_limit_is_clamped_from_1_to_50() {
    assert_eq!(with_limit("screen", 0), 1);
    assert_eq!(with_limit("screen", 1), 1);
    assert_eq!(with_limit("screen", 50), 50);
    assert_eq!(with_limit("screen", 51), 50);
    assert_eq!(with_limit("screen", 500), 50);
    assert_eq!(asked("screen").hits.len(), DEFAULT_LIMIT as usize);
}

#[test]
fn kinds_keep_only_their_hits() {
    let mut input = DocsInput::new("screen key");
    input.kinds = Some(vec![HitKind::Skill]);
    let output = docs(&input).result.unwrap();
    assert_ne!(output.hits.len(), 0);
    assert!(output.hits.iter().all(|hit| hit.kind == HitKind::Skill));
    assert!(output.how.iter().all(|row| row.kind == HitKind::Skill));
}

#[test]
fn the_same_query_answers_the_same_bytes() {
    let once = docs(&DocsInput::new("save the game")).to_json();
    let again = docs(&DocsInput::new("save the game")).to_json();
    assert_eq!(once, again);
    let fresh = search(
        &DocsInput::new("save the game"),
        &Index::new(corpus::chunks()),
        &rows(),
    );
    assert_eq!(fresh.to_json(), once);
}

#[test]
fn every_how_do_i_row_goes_to_a_chunk_of_the_corpus() {
    let rows = rows_of(HOW_DO_I).unwrap();
    assert!(rows.len() >= 30, "{} rows", rows.len());
    let chunks = &Index::embedded().chunks;
    for row in &rows {
        assert!(
            target(&row.go, chunks).is_some(),
            "site/data/how-do-i.toml: `{}` names no section the docs hold",
            row.go
        );
        assert!(!row.ask.is_empty(), "{}: no task", row.go);
        for phrase in &row.ask {
            assert!(
                !tokens(phrase).is_empty(),
                "{}: `{phrase}` is only common words",
                row.go
            );
        }
    }
    assert!(rows_of("[[row]]\nask = 1\n").is_err());
    assert!(target("nowhere/x", chunks).is_none());
    assert!(target("learn/book/actions.md#no-such-heading", chunks).is_none());
    assert!(target("learn/book/actions.md", chunks).is_some());
    let steps = target("skill/shuyi-screen#steps", chunks).unwrap();
    assert_eq!(steps.anchor.as_deref(), Some("steps"));
    let guide = target("guide/isometric.md#until-then", chunks).unwrap();
    assert_eq!(guide.path, "docs/guides/isometric.md");
    let net = target("module/shuyi-net", chunks).unwrap();
    assert_eq!(net.kind, HitKind::Module);
    assert!(
        target("module/shuyi-3d", chunks).is_none(),
        "it isn't built"
    );
}

#[test]
fn an_excerpt_is_cut_on_a_characters_boundary() {
    let text = format!("{}é and more", "a".repeat(EXCERPT - 1));
    let cut = excerpt(&text, 0);
    assert_eq!(cut, format!("{}…", "a".repeat(EXCERPT - 1)));
    assert_eq!(excerpt("short", 0), "short");
    assert_eq!(excerpt("ab", 1), "…b");
    assert_eq!(excerpt("é", 1), "é");
}

#[test]
fn an_excerpt_starts_where_the_rarest_term_is() {
    let early = "the word here\n";
    let late = format!("{}\nlater the name_x is here\n", "filler ".repeat(80));
    let idf = |t: &str| if t == "name_x" { 2.0 } else { 1.0 };
    let terms = tokens("name_x word");
    assert_eq!(excerpt_start(early, &terms, idf), 0);
    let from = excerpt_start(&late, &terms, idf);
    assert!(
        late[from..].starts_with("later the name_x"),
        "{}",
        &late[from..]
    );
    assert_eq!(excerpt_start("nothing", &terms, idf), 0);
}

#[test]
fn its_arguments_are_words_then_flags_anywhere() {
    let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let input = parse_args(&args(&[
        "play",
        "--limit",
        "3",
        "a",
        "sound",
        "--kind",
        "learn,skill",
    ]))
    .unwrap();
    assert_eq!(input.query, "play a sound");
    assert_eq!(input.limit, Some(3));
    assert_eq!(input.kinds, Some(vec![HitKind::Learn, HitKind::Skill]));
    let again = parse_args(&args(&["x", "--kind", "code", "--kind", "example"])).unwrap();
    assert_eq!(again.kinds, Some(vec![HitKind::Code, HitKind::Example]));
    assert_eq!(parse_args(&args(&[""])).unwrap().query, "");
    for wrong in [
        &[][..],
        &["x", "--limit"],
        &["x", "--limit", "-1"],
        &["x", "--kind"],
        &["x", "--kind", "api"],
        &["x", "--bogus"],
    ] {
        assert!(parse_args(&args(wrong)).is_err(), "{wrong:?}");
    }
    let kinds = parse_args(&args(&["x", "--kind", "guide,module"])).unwrap();
    assert_eq!(kinds.kinds, Some(vec![HitKind::Guide, HitKind::Module]));
    let wrong = parse_args(&args(&["x", "--kind", "api"])).unwrap_err();
    assert!(
        wrong.ends_with("one of learn, skill, example, code, guide, module"),
        "{wrong}"
    );
    assert!(usage("shuyi").starts_with("usage: shuyi docs"));
}

#[test]
fn for_people_it_lists_the_rows_then_the_hits() {
    let output = asked("play a sound");
    let said = text(&output);
    assert!(
        said.starts_with("how do I play a sound: skill/shuyi-new-game#sounds\n"),
        "{said}"
    );
    assert!(said.contains("\n  site/content/learn/"), "{said}");
    assert_eq!(text(&DocsOutput::default()), "");
}

/// A small corpus for the property: chunks of a few words each.
fn small_index() -> Index {
    let words = [
        "sound", "screen", "key", "save", "map", "tile", "test", "rule",
    ];
    let chunks = (0..40u32)
        .map(|n| Chunk {
            kind: HitKind::Learn,
            title: words[(n % 8) as usize].to_owned(),
            path: format!("p{}.md", n % 7),
            anchor: None,
            url: None,
            position: n,
            text: (0..=n % 5)
                .map(|k| words[((n + k * 3) % 8) as usize])
                .collect::<Vec<_>>()
                .join(" "),
        })
        .collect();
    Index::new(chunks)
}

proptest! {
    #[test]
    fn hits_are_sorted_and_at_most_the_limit(
        query in proptest::collection::vec("(sound|screen|key|save|map|tile|test|rule|zz)", 1..5),
        limit in 0u32..60,
    ) {
        let index = small_index();
        let mut input = DocsInput::new(query.join(" "));
        input.limit = Some(limit);
        let output = search(&input, &index, &[]).result.unwrap();
        prop_assert!(output.hits.len() <= limit.clamp(1, MAX_LIMIT) as usize);
        for pair in output.hits.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            prop_assert!(a.score > b.score || (a.score == b.score && a.path <= b.path));
        }
    }
}

#[test]
fn the_scores_are_the_same_numbers_on_every_machine() {
    // A fixed corpus and query: CI runs this on Linux and Windows, so a
    // float that rounds otherwise on one of them fails here.
    let index = small_index();
    let output = search(&DocsInput::new("sound tile rule"), &index, &[])
        .result
        .unwrap();
    let scores: Vec<(&str, u64)> = output
        .hits
        .iter()
        .map(|hit| (hit.path.as_str(), hit.score))
        .collect();
    assert_eq!(
        scores,
        [
            ("p2.md", 3264),
            ("p4.md", 3080),
            ("p0.md", 2656),
            ("p4.md", 2508),
            ("p0.md", 2501),
            ("p2.md", 2501),
            ("p6.md", 2365),
            ("p1.md", 2244),
        ]
    );
}

#[test]
fn read_answers_the_text_alone_and_takes_nothing_else() {
    let mut input = DocsInput {
        read: Some("examples/snake/src/rules.rs".to_owned()),
        ..DocsInput::default()
    };
    let output = docs(&input).result.unwrap();
    let read = output.text.clone().unwrap();
    assert!(output.hits.is_empty() && output.how.is_empty());
    // The file as it is, with no line added.
    assert_eq!(text(&output), read);
    input.read = Some("docs/modules.ron#shuyi-ecs".to_owned());
    let module = docs(&input).result.unwrap();
    assert!(text(&module).ends_with("them all.\n"), "{}", text(&module));
    for (query, limit, kinds) in [
        ("sound", None, None),
        ("", Some(1), None),
        ("", None, Some(vec![HitKind::Learn])),
    ] {
        let mut wrong = input.clone();
        wrong.query = query.to_owned();
        wrong.limit = limit;
        wrong.kinds = kinds;
        let answer = docs(&wrong);
        assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    }
    input.read = Some("examples/snake/src/rule.rs".to_owned());
    let answer = docs(&input);
    assert_eq!(answer.code.as_deref(), Some("SH0001"));
    let error = answer.error.unwrap();
    assert!(error.contains("examples/snake/src/rules.rs"), "{error}");
}

#[test]
fn read_is_a_flag_and_each_hit_ends_with_it() {
    let args: Vec<String> = ["--read", "docs/modules.ron"].map(str::to_owned).to_vec();
    assert_eq!(
        parse_args(&args).unwrap().read.as_deref(),
        Some("docs/modules.ron")
    );
    assert!(parse_args(&["--read".to_owned()]).is_err());
    let output = asked("play a sound");
    let printed = text(&output);
    for (hit, block) in output.hits.iter().zip(printed.split("\n\n").skip(1)) {
        let place = hit
            .anchor
            .as_ref()
            .map_or_else(|| hit.path.clone(), |a| format!("{}#{a}", hit.path));
        let open = format!("  shuyi docs --read {place}");
        assert_eq!(block.lines().last(), Some(open.as_str()), "{printed}");
    }
}
