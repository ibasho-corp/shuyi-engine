//! The key, the record and staleness, pure; then each command against a
//! fake runner, as `api`'s tests fake theirs (ticket 3755).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::Path;

use super::*;

const ME: &str = "ibasho-corp/shuyi-engine:t3755-me";
const OTHER: &str = "ibasho-corp/shuyi-engine:t3361-other";
const KEY: &str = "sound-footprint-3fa9c1d20b7e";
/// When the tests run: a day after 1970, so a claim can be older.
const NOW: u64 = 10 * 24 * 3600;

fn places(root: &str) -> Places {
    Places {
        roots: vec![root.to_string()],
        temps: vec![r"C:\Users\x\AppData\Local\Temp".into(), "/tmp".into()],
    }
}

fn names(keys: &[Key]) -> Vec<&str> {
    keys.iter().map(|k| k.key.as_str()).collect()
}

// -- the key --

#[test]
fn the_failure_of_2026_12_03_has_one_key_from_two_worktrees() {
    let windows = "== gate: sound footprint\n\
                   $ cargo xtask footprint-check\n   \
                   Compiling xtask v0.0.0\n    \
                   Finished `dev` profile [unoptimized] target(s) in 41.07s\n\
                   error: D:\\shuyi-engine\\.claude\\worktrees\\t3286-a\\docs\\targets\\desktop.md: \
                   \"glibc's own libraries\" is there 0 times, not once\n\
                   footprint-check: 1 error(s)\n";
    let linux = "error: /home/runner/work/shuyi-engine/docs/targets/desktop.md: \
                 \"glibc's own libraries\" is there 0 times, not once\n\
                 footprint-check: 1 error(s)\n";
    let a = keys(
        "sound footprint",
        windows,
        &places(r"D:\shuyi-engine\.claude\worktrees\t3286-a"),
    );
    let b = keys(
        "sound footprint",
        linux,
        &places("/home/runner/work/shuyi-engine"),
    );
    assert_eq!(a, b);
    assert_eq!(a.len(), 1);
    assert!(a[0].key.starts_with("sound-footprint-"), "{}", a[0].key);
    assert!(is_key(&a[0].key));
    assert_eq!(
        a[0].lines,
        ["error: docs/targets/desktop.md: \"glibc's own libraries\" is there 0 times, not once"]
    );
}

#[test]
fn normalising_takes_out_paths_ids_times_and_line_numbers() {
    let p = places(r"D:\r");
    let cases = [
        (
            r"  --> D:\r\crates\xtask\src\fix.rs:12:5",
            "  --> crates/xtask/src/fix.rs",
        ),
        (r"  --> \\?\D:\R\src\lib.rs:3", "  --> src/lib.rs"),
        (
            r"error: C:\Users\x\AppData\Local\Temp\xtask-ids-a-812-3\src\lib.rs: no such file",
            "error: <tmp>/src/lib.rs: no such file",
        ),
        (
            "error: /tmp/.tmpAb12/out.json: bad",
            "error: <tmp>/out.json: bad",
        ),
        (
            "test result: FAILED. finished in 0.52s",
            "test result: FAILED. finished in <t>",
        ),
        ("it took 120 ms", "it took <t>"),
        (
            "run 20261203101112 failed at 2026-12-03T10:11:12Z",
            "run <n> failed at <time>",
        ),
        (
            "Diff in src/lib.rs at line 12:",
            "Diff in src/lib.rs at line :",
        ),
        ("is there 0 times, not once", "is there 0 times, not once"),
        (
            "error[E0308]: mismatched types",
            "error[E0308]: mismatched types",
        ),
        ("a 2 s wait and 3 seconds", "a <t> wait and 3 seconds"),
        (
            "2026-12-03T10:11:12.1234567Z error: it broke",
            "error: it broke",
        ),
    ];
    for (line, want) in cases {
        assert_eq!(normalise(line, &p), want, "{line}");
    }
}

#[test]
fn two_failed_tests_are_two_keys_and_one_failed_alone_keeps_its_key() {
    let one = "test fix::a ... FAILED\n\nfailures:\n    fix::a\n\n\
               test result: FAILED. 1 passed; 1 failed; finished in 0.2s\n\
               error: test failed, to rerun pass `-p xtask --bin xtask`\n";
    let two = "test fix::a ... FAILED\ntest fix::b ... FAILED\n\
               test result: FAILED. 0 passed; 2 failed; finished in 1.3s\n\
               error: test failed, to rerun pass `-p xtask --bin xtask`\n";
    let p = places("/r");
    let (one, two) = (keys("test", one, &p), keys("test", two, &p));
    assert_eq!(one.len(), 1);
    assert_eq!(two.len(), 2);
    assert!(names(&two).contains(&one[0].key.as_str()));
    assert_eq!(one[0].lines, ["test fix::a FAILED"]);
}

#[test]
fn one_error_has_one_key_alone_and_beside_another() {
    let alone = "error: unused variable `x`\n  --> /a/src/lib.rs:3:9\n   |\n\n\
                 error: could not compile `k` (lib) due to 1 previous error\n";
    let beside = "error[E0425]: cannot find value `y`\n  --> /b/src/main.rs:7:1\n\n\
                  error: unused variable `x`\n  --> /b/src/lib.rs:4:9\n   |\n\n\
                  error: could not compile `k` (lib) due to 2 previous errors\n";
    let alone = keys("clippy", alone, &places("/a"));
    let beside = keys("clippy", beside, &places("/b"));
    assert_eq!(alone.len(), 1);
    assert_eq!(beside.len(), 2);
    assert!(names(&beside).contains(&alone[0].key.as_str()));
    assert_eq!(
        alone[0].lines,
        ["--> src/lib.rs", "error: unused variable `x`"]
    );
}

#[test]
fn a_typo_is_keyed_with_its_file() {
    let here = "error: `foo` should be `bar`\n    ╭▸ .\\src\\a.rs:543:24\n    │\n";
    let there = "error: `foo` should be `bar`\n  ╭▸ ./src/b.rs:3:1\n";
    let p = places("/r");
    let (here, there) = (keys("typos", here, &p), keys("typos", there, &p));
    assert_eq!(
        here[0].lines,
        ["--> src/a.rs", "error: `foo` should be `bar`"]
    );
    assert_ne!(here, there);
}

#[test]
fn a_fmt_diff_is_keyed_by_its_file() {
    let new = "Diff in D:\\r\\src\\lib.rs:12:\n-a\n+b\n";
    let old = "Diff in /w/src/lib.rs at line 30:\n-c\n+d\n";
    let new = keys("fmt", new, &places(r"D:\r"));
    let old = keys("fmt", old, &places("/w"));
    assert_eq!(new, old);
    assert_eq!(new[0].lines, ["Diff in src/lib.rs"]);
}

#[test]
fn an_output_with_no_test_and_no_error_is_one_key_of_its_text() {
    let quiet = "the list is stale\n";
    let built = "   Compiling xtask v0.0.0\nthe list is stale\n    Finished `dev` in 3s\n";
    let p = places("/r");
    assert_eq!(keys("lint", quiet, &p), keys("lint", built, &p));
    assert_eq!(keys("lint", quiet, &p).len(), 1);
    assert_eq!(keys("lint", "\n  \n", &p), []);
}

#[test]
fn a_keys_slug_is_its_gates_name() {
    assert_eq!(slug("sound footprint"), "sound-footprint");
    assert_eq!(slug("Tickets (lint)"), "tickets-lint");
    assert!(is_key(KEY));
    for bad in [
        "sound-footprint",
        "x-3FA9C1D20B7E",
        "-3fa9c1d20b7e",
        "a b-3fa9c1d20b7e",
    ] {
        assert!(!is_key(bad), "{bad}");
    }
}

// -- the record and staleness --

fn record(owner: &str, renewed: u64) -> Record {
    Record {
        owner: owner.into(),
        pr: Some(809),
        seen_on: "0123456789abcdef".into(),
        why: "the footprint's two edits of desktop.md".into(),
        state: State::Fixing,
        renewed,
        took_over: None,
    }
}

#[test]
fn a_record_reads_back_from_its_message() {
    let mut full = record(ME, NOW);
    full.took_over = Some(OTHER.into());
    full.why = "two\nlines".into();
    let back = Record::parse(&format!("tree x\nauthor y\n\n{}", full.message(KEY))).unwrap();
    assert_eq!(
        back,
        Record {
            why: "two lines".into(),
            ..full
        }
    );
    for state in [State::WontFix, State::Landed("abc123".into())] {
        let other = Record {
            state,
            pr: None,
            ..record(OTHER, 7)
        };
        assert_eq!(Record::parse(&other.message(KEY)), Some(other));
    }
    // A `next-id` reservation names an owner and no state.
    assert_eq!(Record::parse("Reserve x\n\nOwner: a/b:c\nNonce: 1\n"), None);
}

#[test]
fn a_claim_goes_stale_at_its_edges() {
    let hour = 3600;
    let at = |age: u64| record(ME, NOW - age);
    assert_eq!(stale(&at(2 * hour - 1), &Pr::None, NOW), None);
    assert!(
        stale(&at(2 * hour), &Pr::None, NOW)
            .unwrap()
            .contains("no open PR")
    );
    assert!(stale(&at(2 * hour), &Pr::Merged(9, "m".into()), NOW).is_some());
    assert_eq!(stale(&at(24 * hour - 1), &Pr::Open(9), NOW), None);
    assert_eq!(stale(&at(24 * hour - 1), &Pr::Unknown, NOW), None);
    assert!(
        stale(&at(24 * hour), &Pr::Open(9), NOW)
            .unwrap()
            .contains("24 h")
    );
    assert!(
        stale(&at(0), &Pr::Closed(9), NOW)
            .unwrap()
            .contains("closed unmerged")
    );
    let accepted = Record {
        state: State::WontFix,
        ..at(100 * hour)
    };
    assert_eq!(stale(&accepted, &Pr::Closed(9), NOW), None);
}

// -- the commands, against a fake runner --

/// A fake [`Runner`]: each answer is a queue for the commands its key
/// starts (`git ls-remote`), the last answer repeating; any other command
/// succeeds and prints nothing. It records every command.
struct Fake {
    answers: RefCell<Vec<(String, VecDeque<Ran>)>>,
    ran: RefCell<Vec<String>>,
}

fn ok(stdout: &str) -> Ran {
    Ran {
        code: None,
        ok: true,
        stdout: stdout.into(),
        stderr: String::new(),
    }
}

fn failed() -> Ran {
    Ran::default()
}

impl Fake {
    fn new() -> Self {
        Self {
            answers: RefCell::new(Vec::new()),
            ran: RefCell::new(Vec::new()),
        }
        .answer("git mktree", &[ok("4b825dc642cb\n")])
        .answer("git commit-tree", &[ok("new0\n")])
        .answer("gh pr list", &[ok("[]")])
        .answer("git merge-base --is-ancestor", &[failed()])
        .answer("git push", &[pushed(KEY)])
        .answer("git ls-remote", &[ok("")])
    }

    fn answer(self, key: &str, answers: &[Ran]) -> Self {
        self.answers
            .borrow_mut()
            .insert(0, (key.into(), answers.iter().cloned().collect()));
        self
    }

    /// `key`'s claim at `commit`, holding `record`.
    fn claim(self, commit: &str, record: &Record) -> Self {
        self.answer(
            &format!("git cat-file commit {commit}"),
            &[ok(&format!("tree 4b825dc642cb\n\n{}", record.message(KEY)))],
        )
    }

    fn ran(&self) -> Vec<String> {
        self.ran.borrow().clone()
    }

    fn ran_one(&self, start: &str) -> String {
        self.ran()
            .into_iter()
            .find(|c| c.starts_with(start))
            .unwrap_or_else(|| panic!("no {start} in {:#?}", self.ran()))
    }
}

impl Runner for Fake {
    fn run(&self, _dir: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
        let command = format!("{program} {}", args.join(" "));
        self.ran.borrow_mut().push(command.clone());
        let mut answers = self.answers.borrow_mut();
        Ok(answers
            .iter_mut()
            .find(|(key, _)| command.starts_with(key.as_str()))
            .map_or_else(
                || ok(""),
                |(_, queue)| {
                    if queue.len() > 1 {
                        queue.pop_front().unwrap_or_default()
                    } else {
                        queue.front().cloned().unwrap_or_default()
                    }
                },
            ))
    }

    fn run_with_env(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
        _env: &[(&str, &str)],
    ) -> Result<Ran, String> {
        self.run(dir, program, args)
    }
}

fn listed(commit: &str) -> Ran {
    ok(&format!("{commit}\t{PREFIX}{KEY}\n"))
}

fn pushed(key: &str) -> Ran {
    ok(&format!(
        "To origin\n*\tnew0:{PREFIX}{key}\t[new reference]\nDone\n"
    ))
}

fn stale_push() -> Ran {
    ok(&format!(
        "To origin\n!\tnew0:{PREFIX}{KEY}\t[rejected] (stale info)\nDone\n"
    ))
}

fn repo<'a>(fake: &'a Fake, clock: &'a dyn Fn() -> u64) -> Repo<'a> {
    Repo {
        root: Path::new("."),
        run: fake,
        now: clock,
        me: Ok(ME.into()),
    }
}

fn keys_of(list: &[&str]) -> Vec<String> {
    list.iter().map(|k| (*k).to_string()).collect()
}

#[test]
fn a_free_key_is_claimed_with_an_empty_lease() {
    let fake = Fake::new();
    let now = || NOW;
    let said = claim(&repo(&fake, &now), &keys_of(&[KEY]), "the footprint").unwrap();
    assert!(!said.taken);
    assert_eq!(said.out[0], format!("mine {KEY}"));
    assert_eq!(
        said.out[1],
        format!("tell: [shuyi-fix] mine {KEY} on t3755-me: the footprint")
    );
    assert!(fake.ran_one("git push").contains(&format!(
        "--force-with-lease={PREFIX}{KEY}: origin new0:{PREFIX}{KEY}"
    )));
    assert!(fake.ran_one("git commit-tree").contains("State: fixing"));
}

#[test]
fn a_held_key_is_taken_and_names_its_owner() {
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim("old1", &record(OTHER, NOW - 60))
        .answer(
            "gh pr list --head t3361-other",
            &[ok(r#"[{"number":809,"state":"OPEN"}]"#)],
        );
    let now = || NOW;
    let said = claim(&repo(&fake, &now), &keys_of(&[KEY]), "me too").unwrap();
    assert!(said.taken);
    assert_eq!(
        said.out,
        [format!(
            "taken {KEY}: fixing: t3361-other (#809); wait with `cargo xtask fix wait {KEY}`"
        )]
    );
    assert!(!fake.ran().iter().any(|c| c.starts_with("git push")));
}

#[test]
fn a_lost_race_is_taken_and_names_the_winner() {
    let fake = Fake::new()
        .answer("git ls-remote", &[ok(""), listed("won1")])
        .claim("won1", &record(OTHER, NOW))
        .answer("git push", &[stale_push()]);
    let now = || NOW;
    let said = claim(&repo(&fake, &now), &keys_of(&[KEY]), "me").unwrap();
    assert!(said.taken);
    assert!(
        said.out[0].contains("fixing: t3361-other (#809)"),
        "{:?}",
        said.out
    );
}

#[test]
fn a_takeover_is_refused_when_a_renewal_landed_first() {
    let old = record(OTHER, NOW - 3 * 3600);
    let renewed = record(OTHER, NOW);
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("old1"), listed("new9")])
        .claim("old1", &old)
        .claim("new9", &renewed)
        .answer("git push", &[stale_push()]);
    let now = || NOW;
    let said = claim(&repo(&fake, &now), &keys_of(&[KEY]), "it is stale").unwrap();
    assert!(said.taken, "{said:?}");
    assert!(
        fake.ran_one("git push")
            .contains(&format!("--force-with-lease={PREFIX}{KEY}:old1 "))
    );
    assert!(
        said.out[0].contains("fixing: t3361-other"),
        "{:?}",
        said.out
    );
}

#[test]
fn a_stale_claim_is_taken_over_and_its_open_pr_told() {
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim("old1", &record(OTHER, NOW - 25 * 3600))
        .answer(
            "gh pr list --head t3361-other",
            &[ok(r#"[{"number":809,"state":"OPEN"}]"#)],
        );
    let now = || NOW;
    let said = claim(&repo(&fake, &now), &keys_of(&[KEY]), "it went stale").unwrap();
    assert!(!said.taken);
    assert_eq!(said.out[0], format!("mine {KEY}"));
    assert!(
        said.out[2].starts_with("tell t3361-other (#809)'s session too"),
        "{:?}",
        said.out
    );
    assert!(
        fake.ran_one("git commit-tree")
            .contains(&format!("Took-over: {OTHER}"))
    );
    assert!(
        fake.ran_one("gh pr comment 809")
            .contains("t3755-me took it over")
    );
}

#[test]
fn a_landed_fix_not_in_head_is_merged_not_claimed() {
    let landed = Record {
        state: State::Landed("abc123".into()),
        ..record(OTHER, NOW)
    };
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim("old1", &landed)
        .answer(
            "git merge-base --is-ancestor abc123 refs/remotes/origin/main",
            &[ok("")],
        );
    let now = || NOW;
    let said = claim(&repo(&fake, &now), &keys_of(&[KEY]), "again").unwrap();
    assert!(said.taken);
    assert!(said.out[0].ends_with("fixed in abc123: `git merge origin/main`"));
}

#[test]
fn release_needs_the_claim_and_its_owner() {
    let now = || NOW;
    let gone = Fake::new();
    let error = release(&repo(&gone, &now), KEY, Some("abc123")).unwrap_err();
    assert!(error.contains("nobody holds"), "{error}");

    let theirs = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim(
            "old1",
            &Record {
                took_over: Some(ME.into()),
                ..record(OTHER, NOW)
            },
        );
    let error = release(&repo(&theirs, &now), KEY, Some("abc123")).unwrap_err();
    assert!(error.contains("is t3361-other (#809)'s now"), "{error}");
    assert!(!theirs.ran().iter().any(|c| c.starts_with("git push")));

    let mine = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim("old1", &record(ME, NOW - 60));
    let said = release(&repo(&mine, &now), KEY, Some("abc123")).unwrap();
    assert_eq!(
        said.out,
        [format!("tell: [shuyi-fix] fixed {KEY} in abc123")]
    );
    assert!(
        mine.ran_one("git commit-tree")
            .contains("State: landed abc123")
    );
    assert!(mine.ran_one("git push").contains(":old1 "));

    let gave_up = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim("old1", &record(ME, NOW - 60))
        .answer(
            "git push",
            &[ok(&format!("-\t:{PREFIX}{KEY}\t[deleted]\n"))],
        );
    let said = release(&repo(&gave_up, &now), KEY, None).unwrap();
    assert!(said.out[0].contains("gave up"), "{said:?}");
    assert!(
        gave_up
            .ran_one("git push")
            .ends_with(&format!("origin :{PREFIX}{KEY}"))
    );
}

#[test]
fn renew_rewrites_the_claims_of_this_branch_and_warns_of_a_takeover() {
    let other_key = "test-0123456789ab";
    let fake = Fake::new()
        .answer(
            "git ls-remote",
            &[ok(&format!(
                "old1\t{PREFIX}{KEY}\nold2\t{PREFIX}{other_key}\n"
            ))],
        )
        .claim("old1", &record(ME, NOW - 3600))
        .answer(
            "git cat-file commit old2",
            &[ok(&Record {
                took_over: Some(ME.into()),
                ..record(OTHER, NOW)
            }
            .message(other_key))],
        );
    let now = || NOW;
    let said = renew(&repo(&fake, &now), &[]);
    assert_eq!(said.out, [format!("renewed {KEY}")]);
    assert!(
        said.warnings[0].contains("took the claim over from this branch"),
        "{said:?}"
    );
    assert!(
        fake.ran_one("git commit-tree")
            .contains(&format!("Renewed: {NOW}"))
    );
}

#[test]
fn wontfix_names_what_owns_it_and_never_overrides_an_owner() {
    let now = || NOW;
    let error = wontfix(&repo(&Fake::new(), &now), &keys_of(&[KEY]), "it is fine").unwrap_err();
    assert!(error.contains("names the ticket"), "{error}");

    let held = Fake::new()
        .answer("git ls-remote", &[listed("old1")])
        .claim("old1", &record(OTHER, NOW));
    let said = wontfix(&repo(&held, &now), &keys_of(&[KEY]), "3910 owns it").unwrap();
    assert!(said.taken);

    let free = Fake::new();
    let said = wontfix(
        &repo(&free, &now),
        &keys_of(&[KEY]),
        "listed in tools/flaky.ron",
    )
    .unwrap();
    assert_eq!(
        said.out,
        [format!("won't fix {KEY}: listed in tools/flaky.ron")]
    );
    assert!(free.ran_one("git commit-tree").contains("State: wontfix"));
}

/// Runs `wait` on `fake`, each sleep moving the clock by `step` seconds;
/// gives what it said and how many times it slept.
fn waiting(fake: &Fake, step: u64) -> (Said, u32) {
    let clock = Cell::new(NOW);
    let now = || clock.get();
    let sleeps = Cell::new(0);
    let said = wait(&repo(fake, &now), &keys_of(&[KEY]), &mut |_| {
        sleeps.set(sleeps.get() + 1);
        clock.set(clock.get() + step);
    })
    .unwrap();
    (said, sleeps.get())
}

#[test]
fn wait_returns_when_the_fix_is_on_main() {
    let landed = Record {
        state: State::Landed("abc123".into()),
        ..record(OTHER, NOW)
    };
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("c1"), listed("c1"), listed("c2")])
        .claim("c1", &record(OTHER, NOW))
        .claim("c2", &landed)
        .answer(
            "gh pr list --head t3361-other",
            &[ok(r#"[{"number":809,"state":"OPEN"}]"#)],
        )
        .answer(
            "git merge-base --is-ancestor abc123 refs/remotes/origin/main",
            &[ok("")],
        );
    let (said, sleeps) = waiting(&fake, 60);
    assert_eq!(sleeps, 2);
    assert_eq!(
        said.out,
        [format!("{KEY}: fixed in abc123: `git merge origin/main`")]
    );
}

#[test]
fn wait_returns_when_the_claim_is_released() {
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("c1"), ok("")])
        .claim("c1", &record(OTHER, NOW))
        .answer("gh pr list", &[ok(r#"[{"number":809,"state":"OPEN"}]"#)]);
    let (said, sleeps) = waiting(&fake, 60);
    assert_eq!(sleeps, 1);
    assert!(
        said.out[0].contains("released, nobody holds it"),
        "{said:?}"
    );
}

#[test]
fn wait_returns_when_the_claim_goes_stale() {
    let fake = Fake::new()
        .answer("git ls-remote", &[listed("c1")])
        .claim("c1", &record(OTHER, NOW));
    let (said, sleeps) = waiting(&fake, 3600);
    assert_eq!(sleeps, 2);
    assert!(
        said.out[0].contains("went stale (not renewed for 2 h"),
        "{said:?}"
    );
    assert!(said.out[0].ends_with(&format!("`cargo xtask fix claim {KEY}`")));
}

#[test]
fn a_failed_gates_lines_name_the_owner_wontfix_or_nobody() {
    let p = places("/r");
    let failure = keys(
        "test",
        "test a ... FAILED\ntest b ... FAILED\ntest c ... FAILED\n",
        &p,
    );
    let [a, b, c] = [&failure[0].key, &failure[1].key, &failure[2].key];
    let wontfix = Record {
        state: State::WontFix,
        why: "3910 owns it".into(),
        ..record(OTHER, NOW)
    };
    let fake = Fake::new()
        .answer(
            "git ls-remote",
            &[ok(&format!("c1\t{PREFIX}{a}\nc2\t{PREFIX}{b}\n"))],
        )
        .answer(
            "git cat-file commit c1",
            &[ok(&record(OTHER, NOW).message(a))],
        )
        .answer("git cat-file commit c2", &[ok(&wontfix.message(b))])
        .answer(
            "gh pr list --head t3361-other",
            &[ok(r#"[{"number":809,"state":"OPEN"}]"#)],
        );
    let now = || NOW;
    let base = [failure[2].clone()];
    let lines = gate_lines(&repo(&fake, &now), &failure, Some(&base));
    assert_eq!(
        lines,
        [
            format!("`{a}`: fixing: t3361-other (#809); wait with `cargo xtask fix wait {a}`"),
            format!("`{b}`: won't fix: 3910 owns it"),
            format!("`{c}`: nobody fixes it yet: `cargo xtask fix claim {c}`; the base fails too"),
        ]
    );
}

#[test]
fn the_requests_read_their_arguments() {
    let parse = |args: &[&str]| Request::parse(&keys_of(args));
    assert_eq!(
        parse(&["claim", KEY, "--why", "mine"]),
        Ok(Request::Claim {
            keys: keys_of(&[KEY]),
            why: "mine".into()
        })
    );
    assert!(parse(&["claim", KEY]).unwrap_err().contains("--why"));
    assert!(parse(&["who", "nope"]).unwrap_err().contains("is no key"));
    assert!(parse(&["release", KEY]).unwrap_err().contains("--landed"));
    assert!(parse(&["release", KEY, "--landed", "a", "--gave-up"]).is_err());
    assert_eq!(
        parse(&["release", KEY, "--gave-up"]),
        Ok(Request::Release {
            key: KEY.into(),
            landed: None
        })
    );
    assert_eq!(parse(&["renew"]), Ok(Request::Renew { keys: Vec::new() }));
    assert_eq!(
        parse(&["key", "sound footprint", "--from", "out.txt"]),
        Ok(Request::Key {
            gate: "sound footprint".into(),
            from: Some("out.txt".into())
        })
    );
}

#[test]
fn the_pr_of_a_branch_is_read_in_each_state() {
    let now = || NOW;
    let pr = |answer: Ran| {
        let fake = Fake::new().answer("gh pr list", &[answer]);
        repo(&fake, &now).pr("t1-x")
    };
    assert_eq!(pr(ok("[]")), Pr::None);
    assert_eq!(pr(ok(r#"[{"number":7,"state":"OPEN"}]"#)), Pr::Open(7));
    assert_eq!(pr(ok(r#"[{"number":7,"state":"CLOSED"}]"#)), Pr::Closed(7));
    assert_eq!(
        pr(ok(
            r#"[{"number":7,"state":"MERGED","mergeCommit":{"oid":"m1"}}]"#
        )),
        Pr::Merged(7, "m1".into())
    );
    assert_eq!(pr(ok("not json")), Pr::Unknown);
    assert_eq!(pr(failed()), Pr::Unknown);
}
