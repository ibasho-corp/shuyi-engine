use std::fs;
use std::path::{Path, PathBuf};

use super::*;

fn adr_text(number: u32, lines: &str) -> String {
    format!(
        "# ADR-{number:04}: Title {number}\n\n- **Status:** Accepted\n- **Date:** 2026-12-05\n\
         {lines}\n## Context\n\nText.\n"
    )
}

fn adr(number: u32, lines: &str) -> Adr {
    parse(&format!("{number:04}-t.md"), &adr_text(number, lines)).unwrap()
}

/// Three ADRs: 0002 extends 0001 §4; 0003 amends 0001 and supersedes 0002.
fn three() -> Vec<Adr> {
    vec![
        adr(1, "- **Governs:** `crates/xtask/`\n"),
        adr(
            2,
            "- **Extends:** ADR-0001 §4 (a sidecar is a settings file)\n- **Governs:** `docs/`\n",
        ),
        adr(
            3,
            "- **Amends:** [ADR-0001](0001-t.md) §2 and §3 (one more\n  rule)\n\
             - **Supersedes:** ADR-0002\n- **Governs:** `crates/xtask/src/ids.rs`\n",
        ),
    ]
}

#[test]
fn a_wrapped_line_a_link_a_section_list_and_a_note_are_read() {
    let a = adr(
        9,
        "- **Amends:** [ADR-0003](0003-x.md) §2–§5 and §8 (the\n  frame's world, `a (b)`); ADR-0007\n",
    );
    assert_eq!(a.problems, Vec::<String>::new());
    assert_eq!(a.forward.len(), 2);
    assert_eq!(a.forward[0].target, 3);
    assert_eq!(a.forward[0].verb, Verb::Amends);
    assert_eq!(a.forward[0].sections, ["§2–§5", "§8"]);
    assert_eq!(
        a.forward[0].detail,
        "§2–§5 and §8 (the frame's world, `a (b)`)"
    );
    assert_eq!(a.forward[0].line, 5);
    assert_eq!(a.forward[1].target, 7);
    assert_eq!(a.forward[1].detail, "");
}

#[test]
fn per_section_notes_and_an_adr_inside_a_note_are_one_item() {
    let refs = references("ADR-0002 §1 (crates), §2 (as ADR-0005 said); ADR-0007 §4").unwrap();
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0].0, 2);
    assert_eq!(refs[0].1, ["§1", "§2"]);
    assert_eq!(refs[0].2, "§1 (crates), §2 (as ADR-0005 said)");
    assert_eq!(refs[1], (7, vec!["§4".to_owned()], "§4".to_owned()));
}

#[test]
fn a_game_adr_is_skipped() {
    let refs = references("game ADR-0004 (determinism), ADR-0002 §8, game ADR-0017").unwrap();
    assert_eq!(refs, vec![(2, vec!["§8".to_owned()], "§8".to_owned())]);
    assert_eq!(references("game ADR-0004 (a pure core)").unwrap(), vec![]);
}

#[test]
fn words_outside_a_note_are_refused_with_the_line() {
    for bad in [
        "one sentence of ADR-0004 §3",
        "ADR-0066, which chose the mixer",
        "ADR-0027's sentences on personas",
        "nothing",
        "ADR-0001 (open",
    ] {
        assert!(references(bad).is_err(), "{bad}");
    }
    let a = adr(5, "- **Extends:** ADR-0066, which chose it\n");
    assert_eq!(a.problems.len(), 1);
    assert!(
        a.problems[0].starts_with("docs/adr/0005-t.md:5: `Extends:`"),
        "{:?}",
        a.problems
    );
}

#[test]
fn governs_names_backticked_paths_without_globs() {
    assert_eq!(
        governs("`crates/xtask/`, `docs/adr/README.md`").unwrap(),
        ["crates/xtask/", "docs/adr/README.md"]
    );
    for bad in ["crates/xtask/", "`crates/*.rs`", "`/abs`", "`../up`", "``"] {
        assert!(governs(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_graph_lists_each_later_change_and_a_whole_supersede_sets_the_state() {
    let adrs = three();
    let changes = changes(&adrs);
    let first = &changes[&1];
    assert_eq!(first.len(), 2);
    assert_eq!((first[0].by, first[0].verb), (2, Verb::Extends));
    assert_eq!((first[1].by, first[1].verb), (3, Verb::Amends));
    assert_eq!(superseded_by(first), None);
    assert_eq!(superseded_by(&changes[&2]), Some(3));
    assert_eq!(
        row_status("Accepted; its tickets are parked", &changes[&2]),
        "Superseded; its tickets are parked; superseded by ADR-0003"
    );
}

#[test]
fn the_block_and_the_row_are_rendered_for_three_adrs() {
    let adrs = three();
    let changes = changes(&adrs);
    assert_eq!(
        render_block(&changes[&1]),
        "\n- **Extended by [ADR-0002](0002-t.md):** §4 (a sidecar is a settings file)\n\
         - **Amended by [ADR-0003](0003-t.md):** §2 and §3 (one more rule)\n"
    );
    assert_eq!(
        render_block(&changes[&2]),
        "\n- **Superseded by [ADR-0003](0003-t.md)**\n"
    );
    assert_eq!(
        row_status("Accepted", &changes[&1]),
        "Accepted; extended by ADR-0002 §4 (a sidecar is a settings file); amended by ADR-0003 \
         §2 and §3 (one more rule)"
    );
    assert!(!changes.contains_key(&3));
}

#[test]
fn the_block_goes_under_the_bullets_is_replaced_and_is_taken_out() {
    let adrs = three();
    let changes = changes(&adrs);
    let body = render_block(&changes[&1]);
    let written = with_block(&adrs[0].text, Some(&body));
    let expected = format!(
        "# ADR-0001: Title 1\n\n- **Status:** Accepted\n- **Date:** 2026-12-05\n\
         - **Governs:** `crates/xtask/`\n{BEGIN}{body}{END}\n\n## Context\n\nText.\n"
    );
    assert_eq!(written, expected);
    // Read again, the block is no bullet of its own, and writing again
    // changes nothing.
    let again = parse("0001-t.md", &written).unwrap();
    assert_eq!(again.forward, adrs[0].forward);
    assert_eq!(with_block(&written, Some(&body)), written);
    assert_eq!(with_block(&written, None), adrs[0].text);
}

#[test]
fn check_finds_a_hand_edited_block_a_missing_adr_and_a_stale_path() {
    let mut adrs = three();
    let changes = changes(&adrs);
    adrs[0].text = with_block(&adrs[0].text, Some(&render_block(&changes[&1])));
    adrs[1].text = with_block(&adrs[1].text, Some(&render_block(&changes[&2])));
    assert_eq!(stale_blocks(&adrs), Vec::<String>::new());
    adrs[0].text = adrs[0].text.replace("one more rule", "edited by hand");
    let stale = stale_blocks(&adrs);
    assert_eq!(stale.len(), 1);
    assert!(stale[0].starts_with("docs/adr/0001-t.md: "), "{stale:?}");

    let tracked = [
        "crates/xtask/src/ids.rs".to_owned(),
        "docs/README.md".to_owned(),
    ];
    assert_eq!(lint(&adrs, &tracked), Vec::<String>::new());
    let mut adrs = three();
    adrs.push(adr(
        4,
        "- **Extends:** ADR-0099 §1\n- **Narrows:** ADR-0004\n",
    ));
    adrs.push(adr(5, "- **Governs:** `crates/gone/`, `docs/`\n"));
    let errors = lint(&adrs, &tracked);
    assert_eq!(errors.len(), 4, "{errors:#?}");
    assert!(
        errors[0]
            .starts_with("docs/adr/0004-t.md:5: `Extends:` names ADR-0099, which doesn't exist")
    );
    assert!(
        errors[1].starts_with("docs/adr/0004-t.md:6: `Narrows:` names ADR-0004, which isn't older")
    );
    assert!(errors[2].starts_with("docs/adr/0004-t.md:1: no `- **Governs:**` line"));
    assert!(errors[3].starts_with("docs/adr/0005-t.md:5: `Governs:` names `crates/gone/`"));
}

#[test]
fn a_superseded_adr_needs_no_governs_line() {
    let adrs = vec![
        adr(1, ""),
        adr(2, "- **Supersedes:** ADR-0001\n- **Governs:** `docs/`\n"),
    ];
    assert_eq!(lint(&adrs, &["docs/a.md".to_owned()]), Vec::<String>::new());
}

#[test]
fn adrs_for_a_file_under_a_folder_the_folder_and_an_ungoverned_path() {
    let adrs = three();
    let report = adrs_for(&adrs, &["crates/xtask/src/ids.rs".to_owned()]);
    assert_eq!(
        report,
        "crates/xtask/src/ids.rs:\n  ADR-0001: Title 1 (docs/adr/0001-t.md)\n    extended by \
         ADR-0002 §4 (a sidecar is a settings file) (docs/adr/0002-t.md)\n    amended by \
         ADR-0003 §2 and §3 (one more rule) (docs/adr/0003-t.md)\n  ADR-0003: Title 3 \
         (docs/adr/0003-t.md)\n"
    );
    // A folder lists the ADRs that govern it and those that govern a path
    // under it.
    let folder = adrs_for(&adrs, &["crates/xtask".to_owned()]);
    assert!(
        folder.contains("ADR-0001") && folder.contains("ADR-0003:"),
        "{folder}"
    );
    let under = adrs_for(&adrs, &["crates/xtask/src/".to_owned()]);
    assert!(
        under.contains("ADR-0001") && under.contains("ADR-0003:"),
        "{under}"
    );
    // 0002 governs docs/, but 0003 supersedes it whole.
    let none = adrs_for(
        &adrs,
        &["docs/README.md".to_owned(), "crates/xtasks".to_owned()],
    );
    assert_eq!(
        none,
        "docs/README.md:\n  no ADR governs this path\ncrates/xtasks:\n  no ADR governs this path\n"
    );
}

#[test]
fn untouched_fails_a_block_edited_in_a_pr_and_passes_a_new_forward_line() {
    let root = temp("untouched");
    let dir = root.join(ADR_DIR);
    git(&root, &["init", "-q", "-b", "main"]).unwrap();
    git(&root, &["config", "user.email", "t@example.com"]).unwrap();
    git(&root, &["config", "user.name", "t"]).unwrap();
    let mut adrs = three();
    let changes = changes(&adrs);
    adrs[0].text = with_block(&adrs[0].text, Some(&render_block(&changes[&1])));
    for adr in &adrs {
        fs::write(dir.join(&adr.row.file), &adr.text).unwrap();
    }
    commit_all(&root);
    // A new ADR and an edited Status line pass: the block is the base's.
    fs::write(
        dir.join("0004-t.md"),
        adr_text(4, "- **Extends:** ADR-0001 §9\n"),
    )
    .unwrap();
    let status = adrs[0]
        .text
        .replace("Accepted", "Accepted; its tickets are parked");
    fs::write(dir.join("0001-t.md"), &status).unwrap();
    assert_eq!(untouched_blocks(&root, "main"), Vec::<String>::new());
    // Writing the block in the PR fails.
    fs::write(
        dir.join("0001-t.md"),
        status.replace("one more rule", "by hand"),
    )
    .unwrap();
    let errors = untouched_blocks(&root, "main");
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].starts_with("docs/adr/0001-t.md: the changed-by block"),
        "{errors:?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The repository after the migration: the lint passes, and writing the
/// blocks twice gives what writing them once does.
#[test]
fn the_repository_passes_and_writing_is_a_fixed_point() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let adrs = load(&root).unwrap();
    let tracked = tracked(&root).unwrap();
    assert_eq!(lint(&adrs, &tracked), Vec::<String>::new());
    let changes = changes(&adrs);
    let once: Vec<Adr> = adrs
        .iter()
        .map(|adr| {
            let text = rewritten(adr, changes.get(&adr.row.number)).unwrap_or(adr.text.clone());
            parse(&adr.row.file, &text).unwrap()
        })
        .collect();
    assert_eq!(stale_blocks(&once), Vec::<String>::new());
    assert!(adrs_for(&adrs, &["crates/xtask/src/ids.rs".to_owned()]).contains("  ADR-"));
}

fn temp(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("xtask-adrs-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(ADR_DIR)).unwrap();
    root
}

fn commit_all(root: &Path) {
    git(root, &["add", "-A"]).unwrap();
    git(root, &["commit", "-q", "-m", "base"]).unwrap();
}
