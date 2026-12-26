use super::*;

/// A judge of cells, and the job that records its `windows*` ones.
const JUDGE: &str = "gate / judge";
const RECORDER: &str = "gate / record";

fn ledger(entries: &str) -> Ledger {
    parse(&format!(
        r#"(
            matrices: [(job: "{JUDGE}", artifact: "gate", recorded: [(platforms: "windows", job: "{RECORDER}")])],
            entries: [{entries}],
        )"#
    ))
    .unwrap()
}

const SOUND_CPU: &str = r#"(
    cell: Matrix(platform: "browser-chromium", check: "perf:cpu_ms"),
    ticket: "2068", seen: "2026-11-08", rate: (failed: 1, runs: 20), runs: ["CI run 1"],
)"#;
const WINDOWS_CPU: &str = r#"(
    cell: Matrix(platform: "windows-in-house", check: "perf:cpu_ms"),
    ticket: "2068", seen: "2026-11-12", rate: (failed: 1, runs: 20), runs: ["CI run 2"],
)"#;
const LABEL: &str = r#"(
    cell: Job("api-label"),
    ticket: "2999", seen: "2026-11-01", rate: (failed: 2, runs: 30), runs: ["CI run 3"],
)"#;
const TEST: &str = r#"(
    cell: Test(job: "test", name: "audio::tests::starts"),
    ticket: "2998", seen: "2026-11-01", rate: (failed: 1, runs: 10), runs: ["CI run 4"],
)"#;

const PROFILE: &str = r#"(
    cell: Log(job: "coverage", text: "invalid instrumentation profile data"),
    ticket: "3910", seen: "2026-12-05", rate: (failed: 2, runs: 40), runs: ["CI run 5"],
)"#;
const HANG: &str = r#"(
    cell: Step(job: "sound / windows", step: "Move the endpoint"),
    ticket: "3997", seen: "2026-12-11", rate: (failed: 3, runs: 40), runs: ["CI run 6"],
)"#;

fn job(name: &str, id: u64, failed: bool) -> Job {
    Job {
        name: name.to_string(),
        id,
        failed,
        failed_tests: Vec::new(),
        matrix_cells: None,
        log: String::new(),
        failed_step: None,
    }
}

fn steps(steps: &[(&str, Option<&str>)]) -> Vec<StepRecord> {
    steps
        .iter()
        .map(|(name, conclusion)| StepRecord {
            name: (*name).to_string(),
            conclusion: conclusion.map(str::to_string),
        })
        .collect()
}

/// A failed job whose log is `log`.
fn logged(name: &str, log: &str) -> Job {
    Job {
        failed_tests: failed_tests(log),
        log: log.to_string(),
        ..job(name, 20, true)
    }
}

/// A failed job that failed in `step`.
fn stepped(name: &str, step: &str) -> Job {
    Job {
        failed_step: Some(step.to_string()),
        ..job(name, 21, true)
    }
}

fn judged(cells: &[(&str, &str)]) -> Job {
    Job {
        matrix_cells: Some(
            cells
                .iter()
                .map(|(p, c)| ((*p).to_string(), (*c).to_string()))
                .collect(),
        ),
        ..job(JUDGE, 10, true)
    }
}

#[test]
fn the_checked_in_ledger_parses_and_names_open_tickets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(LEDGER)).unwrap();
    // An empty ledger is a valid one.
    let ledger = parse(&text).unwrap();
    let open: Vec<String> = std::fs::read_dir(root.join("tickets/open"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy()[..4].to_string())
        .collect();
    let open: HashSet<&str> = open.iter().map(String::as_str).collect();
    assert_eq!(
        check_tickets(&ledger, &open, &HashSet::new()),
        Vec::<String>::new()
    );
}

#[test]
fn each_cell_kind_parses() {
    let ledger = ledger(&[SOUND_CPU, LABEL, TEST].join(","));
    assert_eq!(
        ledger.entries[0].cell,
        Cell::Matrix {
            platform: "browser-chromium".into(),
            check: "perf:cpu_ms".into(),
        }
    );
    assert_eq!(ledger.entries[1].cell, Cell::Job("api-label".into()));
    assert_eq!(
        ledger.entries[2].cell,
        Cell::Test {
            job: "test".into(),
            name: "audio::tests::starts".into(),
        }
    );
    assert_eq!(
        ledger.entries[0].to_string(),
        "cell `browser-chromium perf:cpu_ms` (ticket 2068, 1 in 20, seen 2026-11-08)"
    );
}

#[test]
fn a_bad_entry_is_refused_with_each_reason() {
    let errors = parse(
        r#"(entries: [
            (cell: Job("a"), ticket: "68", seen: "8 Nov", rate: (failed: 0, runs: 20), runs: []),
            (cell: Job("a"), ticket: "2068", seen: "2026-11-08", rate: (failed: 3, runs: 2), runs: ["x"]),
        ])"#,
    )
    .unwrap_err();
    let all = errors.join("\n");
    assert!(all.contains("not a four-digit id"), "{all}");
    assert!(all.contains("not YYYY-MM-DD"), "{all}");
    assert!(all.contains("0 in 20"), "{all}");
    assert!(all.contains("3 in 2"), "{all}");
    assert!(all.contains("no runs named"), "{all}");
    assert!(all.contains("listed twice"), "{all}");
    assert_eq!(errors.len(), 6);
}

#[test]
fn a_log_and_a_step_cell_parse_and_need_their_words() {
    let ledger = ledger(&[PROFILE, HANG].join(","));
    assert_eq!(
        ledger.entries[0].cell.to_string(),
        "log line `invalid instrumentation profile data` of `coverage`"
    );
    assert_eq!(
        ledger.entries[1].cell.to_string(),
        "step `Move the endpoint` of `sound / windows`"
    );
    let errors = parse(
        r#"(entries: [
            (cell: Log(job: "a", text: " "), ticket: "2068", seen: "2026-11-08", rate: (failed: 1, runs: 2), runs: ["x"]),
            (cell: Step(job: "a", step: ""), ticket: "2068", seen: "2026-11-08", rate: (failed: 1, runs: 2), runs: ["x"]),
        ])"#,
    )
    .unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].contains("would match any log"), "{errors:?}");
    assert!(errors[1].contains("the step is empty"), "{errors:?}");
}

#[test]
fn the_step_a_job_failed_in_is_its_first_failure_else_its_first_unfinished() {
    assert_eq!(
        failed_step(&steps(&[
            ("Set up", Some("success")),
            ("Cache", Some("skipped")),
            ("Build", None),
            ("Test", Some("failure")),
        ]))
        .as_deref(),
        Some("Test")
    );
    // The runner was lost in `Move`: it and every step after have none.
    assert_eq!(
        failed_step(&steps(&[
            ("Set up", Some("success")),
            ("Skipped", Some("skipped")),
            ("Move", None),
            ("Upload", None),
        ]))
        .as_deref(),
        Some("Move")
    );
    assert_eq!(
        failed_step(&steps(&[
            ("Set up", Some("success")),
            ("Skip", Some("skipped"))
        ])),
        None
    );
}

#[test]
fn a_log_entry_explains_a_job_whose_log_holds_it_and_no_failed_test() {
    let ledger = ledger(PROFILE);
    let corrupt = "2026-12-12T15:30:00.1Z error: invalid instrumentation profile data (file header is corrupt)\n";
    let (decision, notes) = rerun(&ledger, &[logged("coverage", corrupt)], 1);
    assert_eq!(decision, Rerun::Failed, "{notes:?}");
    assert!(notes[0].contains("log line `invalid"), "{notes:?}");

    // A failed test beside the line is a real failure.
    let tested = logged("coverage", &format!("{corrupt}test a::b ... FAILED\n"));
    let (decision, notes) = rerun(&ledger, &[tested], 1);
    assert_eq!(decision, Rerun::None);
    assert!(
        notes[0].contains("test `a::b` of `coverage` not listed"),
        "{notes:?}"
    );
    // Another job, or a log without the line.
    assert_eq!(
        rerun(&ledger, &[logged("bench", corrupt)], 1).0,
        Rerun::None
    );
    assert_eq!(
        rerun(&ledger, &[logged("coverage", "error: no space left\n")], 1).0,
        Rerun::None
    );
}

#[test]
fn a_step_entry_explains_a_job_failed_or_lost_in_that_step() {
    let ledger = ledger(HANG);
    let (decision, notes) = rerun(
        &ledger,
        &[stepped("sound / windows", "Move the endpoint")],
        1,
    );
    assert_eq!(decision, Rerun::Failed, "{notes:?}");
    assert!(notes[0].contains("step `Move the endpoint`"), "{notes:?}");

    // A step that never finished, read from the job's steps.
    let lost = Job {
        failed_step: failed_step(&steps(&[
            ("Set up", Some("success")),
            ("Move the endpoint", None),
        ])),
        ..job("sound / windows", 5, true)
    };
    assert_eq!(rerun(&ledger, &[lost], 1).0, Rerun::Failed);

    // Another step, or the same step of another job.
    let (decision, notes) = rerun(&ledger, &[stepped("sound / windows", "Build")], 1);
    assert_eq!(decision, Rerun::None);
    assert!(
        notes[0].contains("no failed test in its log, and no entry for its step `Build`"),
        "{notes:?}"
    );
    assert_eq!(
        rerun(&ledger, &[stepped("sound / macos", "Move the endpoint")], 1).0,
        Rerun::None
    );
    // A failed test in that step is a test, not the step.
    let mut tested = stepped("sound / windows", "Move the endpoint");
    tested.failed_tests = vec!["a::b".into()];
    assert_eq!(rerun(&ledger, &[tested], 1).0, Rerun::None);
}

#[test]
fn an_unknown_field_is_refused() {
    assert!(parse(r#"(entries: [(cell: Job("a"), ticket: "2068", seen: "2026-11-08", rate: (failed: 1, runs: 2), runs: ["x"], note: "")])"#).is_err());
}

#[test]
fn an_entry_whose_ticket_is_done_fails_and_an_open_one_passes() {
    let ledger = ledger(&[SOUND_CPU, LABEL].join(","));
    let open = HashSet::from(["2999"]);
    let done = HashSet::from(["2068"]);
    let errors = check_tickets(&ledger, &open, &done);
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("ticket 2068, which is done"),
        "{}",
        errors[0]
    );

    let errors = check_tickets(&ledger, &HashSet::from(["2068"]), &HashSet::new());
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("2999, which doesn't exist"),
        "{}",
        errors[0]
    );
}

#[test]
fn failed_tests_are_read_from_a_timestamped_log() {
    let log = "2026-11-08T17:51:33.1Z test a::b ... ok\n\
               2026-11-08T17:51:33.2Z test a::c ... FAILED\n\
               2026-11-08T17:51:33.3Z test a::c ... FAILED\n\
               test d ... FAILED\r\n\
               test a b c ... FAILED\n\
               failures:\n";
    assert_eq!(failed_tests(log), vec!["a::c", "d"]);
}

/// nextest 0.9.152's lines on a GitHub log (ticket 3925): a pass, a slow
/// test, each kind of failure with its progress counter, a retry, the
/// closing summary repeating them, and the output headers between.
#[test]
fn failed_tests_are_read_from_a_nextest_log() {
    let log = "\
2026-12-11T07:01:02.1Z         PASS [   0.054s] (   1/8387) shuyi-core a::passes
2026-12-11T07:01:02.2Z         SLOW [> 60.000s] (─────────) shuyi-cli::it cli::slow
2026-12-11T07:01:02.3Z         FAIL [   0.123s] (   2/8387) shuyi-core::it rules::fails
2026-12-11T07:01:02.4Z --- STDOUT:              shuyi-core::it rules::fails ---
2026-12-11T07:01:02.5Z      TIMEOUT [ 120.003s] (   3/8387) xtask flaky::hangs
2026-12-11T07:01:02.6Z      SIGSEGV [   1.000s] (   4/8387) shuyi-app audio::crashes
2026-12-11T07:01:02.7Z      SIGABRT [   1.000s] shuyi-app audio::aborts
2026-12-11T07:01:02.8Z      SIGKILL [   1.000s] shuyi-app audio::killed
2026-12-11T07:01:02.9Z        ABORT [   1.000s] shuyi-app audio::windows_abort
2026-12-11T07:01:03.0Z   TRY 2 FAIL [   0.200s] (   5/8387) trails::it net::retried
2026-12-11T07:01:03.0Z  FAIL + LEAK [   0.300s] (   6/8387) shuyi-guard::hook leaks_and_fails
2026-12-11T07:01:03.0Z    LEAK-FAIL [   0.300s] (   7/8387) shuyi-guard::hook leaks_only
2026-12-11T07:01:03.0Z         LEAK [   0.300s] (   8/8387) shuyi-guard::hook leaks_but_passes
2026-12-11T07:01:03.0Z        XFAIL [   0.000s] (   9/8387) shuyi-net::director cant_start
2026-12-11T07:01:03.0Z       SIGILL [   0.100s] (  10/8387) shuyi-app audio::illegal
2026-12-11T07:01:03.0Z ABORT SIG 77 [   0.100s] (  11/8387) shuyi-app audio::unnamed
2026-12-11T07:01:03.0Z  TRY 2 FL+LK [   0.100s] (  12/8387) shuyi-app audio::retried_leak
2026-12-11T07:01:03.0Z   TRY 2 SEGV [   0.100s] (  13/8387) shuyi-app audio::retried_crash
2026-12-11T07:01:03.0Z    TRY 3 TMT [   9.000s] (  14/8387) shuyi-app audio::retried_hang
2026-12-11T07:01:03.0Z TRY 2 LKFAIL [   0.100s] (  15/8387) shuyi-app audio::retried_leak_only
2026-12-11T07:01:03.0Z TRY 2 SIG 77 [   0.100s] (  16/8387) shuyi-app audio::retried_unnamed
2026-12-11T07:01:03.0Z   TRY 2 PASS [   0.100s] (  17/8387) shuyi-app audio::retried_passes
2026-12-11T07:01:03.0Z TIMEOUT-PASS [   0.100s] (  18/8387) shuyi-app audio::slow_but_passes
2026-12-11T07:01:03.1Z ────────────
2026-12-11T07:01:03.2Z      Summary [ 300.000s] 8387 tests run: 8370 passed, 17 failed, 12 skipped
2026-12-11T07:01:03.3Z         FAIL [   0.123s] (   2/8387) shuyi-core::it rules::fails
2026-12-11T07:01:03.4Z      TIMEOUT [ 120.003s] (   3/8387) xtask flaky::hangs
";
    assert_eq!(
        failed_tests(log),
        vec![
            "rules::fails",
            "flaky::hangs",
            "audio::crashes",
            "audio::aborts",
            "audio::killed",
            "audio::windows_abort",
            "net::retried",
            "leaks_and_fails",
            "leaks_only",
            "cant_start",
            "audio::illegal",
            "audio::unnamed",
            "audio::retried_leak",
            "audio::retried_crash",
            "audio::retried_hang",
            "audio::retried_leak_only",
            "audio::retried_unnamed",
        ]
    );
}

/// Coloured, untimestamped, and lines that only look like a failure.
#[test]
fn nextest_failures_are_read_through_colours_and_nothing_else_is() {
    let log = "\u{1b}[31;1m        FAIL\u{1b}[0m [   0.123s] \u{1b}[35mshuyi-ui\u{1b}[0m \u{1b}[36mlist::\u{1b}[0m\u{1b}[34mscrolls\u{1b}[0m\n\
               FAIL [   0.1s] only-a-binary\n\
               FAIL [ soon ] shuyi-ui list::no_time\n\
               FAILED [   0.1s] shuyi-ui list::not_a_status\n\
               TRY x FAIL [   0.1s] shuyi-ui list::bad_try\n\
               SIG [   0.1s] shuyi-ui list::bare_sig\n\
               SIGsegv [   0.1s] shuyi-ui list::lower_sig\n\
               SEGV [   0.1s] shuyi-ui list::bare_name_without_a_retry\n\
               SIGNAL [   0.1s] shuyi-ui list::not_a_signal\n\
               EXECFAIL [   0.1s] shuyi-ui list::not_nextests\n\
               FAIL + LEAKY [   0.1s] shuyi-ui list::not_leak\n\
               error: test run failed\n";
    assert_eq!(failed_tests(log), vec!["list::scrolls"]);
}

/// A job's log may hold both runners' lines (CI's `test` job runs the
/// doctests with `cargo test --doc` after nextest), read in order. A
/// doctest keeps its whole name.
#[test]
fn both_runners_lines_are_read_from_one_log() {
    let log = "        FAIL [   0.123s] (1/2) shuyi-core::it rules::fails\n\
               test crates/core/src/lib.rs - Grid (line 12) ... FAILED\n\
               test a::b ... FAILED\n\
               \u{1b}[32m        PASS\u{1b}[0m [   0.1s] shuyi-core rules::fails_not\n";
    assert_eq!(
        failed_tests(log),
        vec![
            "rules::fails",
            "crates/core/src/lib.rs - Grid (line 12)",
            "a::b"
        ]
    );
}

#[test]
fn matrix_cells_are_the_mandatory_ones_that_did_not_pass() {
    let matrix = r#"{"cells": [
        {"platform": "a", "check": "x", "mandatory": true, "status": "passed"},
        {"platform": "a", "check": "y", "mandatory": true, "status": "failed"},
        {"platform": "b", "check": "z", "mandatory": false, "status": "failed"},
        {"platform": "c", "check": "w", "mandatory": true, "status": "inconclusive"}
    ]}"#;
    assert_eq!(
        matrix_cells(matrix).unwrap(),
        vec![("a".into(), "y".into()), ("c".into(), "w".into())]
    );
}

#[test]
fn a_listed_matrix_cell_reruns_the_failed_jobs_once() {
    let ledger = ledger(SOUND_CPU);
    let jobs = [
        judged(&[("browser-chromium", "perf:cpu_ms")]),
        job(RECORDER, 11, false),
        job("ci-result", 12, true),
    ];
    let (decision, notes) = rerun(&ledger, &jobs, 1);
    assert_eq!(decision, Rerun::Failed);
    assert!(
        notes[0].contains("browser-chromium perf:cpu_ms` (ticket 2068"),
        "{notes:?}"
    );
    // The re-run isn't re-run again.
    assert_eq!(rerun(&ledger, &jobs, 2).0, Rerun::None);
}

#[test]
fn a_cell_not_listed_gets_no_rerun() {
    let ledger = ledger(SOUND_CPU);
    let jobs = [judged(&[
        ("browser-chromium", "perf:cpu_ms"),
        ("linux-native", "signal:tone"),
    ])];
    let (decision, notes) = rerun(&ledger, &jobs, 1);
    assert_eq!(decision, Rerun::None);
    assert!(
        notes[0].contains("`linux-native signal:tone` not listed"),
        "{notes:?}"
    );

    // A listed cell with another job failing on something not listed.
    let jobs = [
        judged(&[("browser-chromium", "perf:cpu_ms")]),
        job("clippy", 3, true),
    ];
    let (decision, notes) = rerun(&ledger, &jobs, 1);
    assert_eq!(decision, Rerun::None);
    assert!(
        notes[0].contains("`clippy` failed with no failed test"),
        "{notes:?}"
    );

    // The gate failed before it judged a cell.
    let (decision, _) = rerun(&ledger, &[job(JUDGE, 1, true)], 1);
    assert_eq!(decision, Rerun::None);
    let (decision, _) = rerun(&ledger, &[judged(&[])], 1);
    assert_eq!(decision, Rerun::None);
}

#[test]
fn nothing_failed_is_no_rerun() {
    let ledger = ledger(SOUND_CPU);
    assert_eq!(
        rerun(&ledger, &[job("fmt", 1, false)], 1),
        (Rerun::None, Vec::new())
    );
}

#[test]
fn a_windows_cell_reruns_the_job_that_records_windows() {
    let ledger = ledger(&[SOUND_CPU, WINDOWS_CPU, LABEL].join(","));
    let jobs = [
        judged(&[
            ("windows-in-house", "perf:cpu_ms"),
            ("browser-chromium", "perf:cpu_ms"),
        ]),
        job(RECORDER, 11, false),
    ];
    assert_eq!(rerun(&ledger, &jobs, 1).0, Rerun::Job(11));

    // With another listed job failing too, one call can't re-run both.
    let jobs = [
        judged(&[("windows-in-house", "perf:cpu_ms")]),
        job(RECORDER, 11, false),
        job("api-label", 12, true),
    ];
    let (decision, notes) = rerun(&ledger, &jobs, 1);
    assert_eq!(decision, Rerun::None);
    assert!(notes[0].contains("other jobs failed too"), "{notes:?}");
}

/// With the checked-in ledger's own `matrices`, one failed cell of each platform the
/// sound gate judges re-runs the job that recorded it.
#[test]
fn a_sound_cell_reruns_its_own_platforms_recorder() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut sound = read_ledger(&root).unwrap();
    let gate = "sound-parity / sound-parity";
    let systems = ["linux", "browser", "windows", "macos"];
    let recorders: Vec<Job> = (11..)
        .zip(systems)
        .map(|(id, system)| job(&format!("{gate}-{system}"), id, false))
        .collect();
    for (system, recorder) in systems.iter().zip(&recorders) {
        let platform = format!("{system}-in-house");
        sound.entries = ledger(&format!(
            r#"(
                cell: Matrix(platform: "{platform}", check: "perf:cpu_ms"),
                ticket: "4261", seen: "2026-12-22", rate: (failed: 1, runs: 20), runs: ["CI run 7"],
            )"#
        ))
        .entries;
        let mut judge = job(gate, 1, true);
        judge.matrix_cells = Some(vec![(platform, "perf:cpu_ms".to_owned())]);
        let mut jobs = recorders.clone();
        jobs.push(judge);
        let (decision, notes) = rerun(&sound, &jobs, 1);
        assert_eq!(decision, Rerun::Job(recorder.id), "{notes:?}");
    }
}

#[test]
fn a_listed_job_or_test_matches() {
    let ledger = ledger(&[LABEL, TEST].join(","));
    let mut test = job("test", 2, true);
    test.failed_tests = vec!["audio::tests::starts".into()];
    let (decision, notes) = rerun(&ledger, &[job("api-label", 1, true), test.clone()], 1);
    assert_eq!(decision, Rerun::Failed);
    assert!(
        notes[0].contains("`api-label` on job `api-label`"),
        "{notes:?}"
    );
    assert!(
        notes[0].contains("`test` on test `audio::tests::starts` of `test`"),
        "{notes:?}"
    );

    // The same test name in another job isn't listed.
    let mut other = test.clone();
    other.name = "determinism".into();
    assert_eq!(rerun(&ledger, &[other], 1).0, Rerun::None);
    // Nor is a second failed test beside it.
    let mut second = test.clone();
    second.failed_tests.push("audio::tests::stops".into());
    assert_eq!(rerun(&ledger, &[second], 1).0, Rerun::None);
}

/// A doctest that failed in the step after nextest's, beside a listed
/// test, is named, so the leg gets no re-run and the report says it.
#[test]
fn a_doctest_beside_a_listed_test_stops_the_rerun() {
    let ledger = ledger(TEST);
    let mut test = job("test", 2, true);
    test.failed_tests = failed_tests(
        "        FAIL [   0.123s] (1/2) shuyi-app audio::tests::starts\n\
         test crates/app/src/lib.rs - run_game (line 40) ... FAILED\n",
    );
    assert_eq!(rerun(&ledger, &[test.clone()], 1).0, Rerun::None);
    let report = report(&ledger, &[test], 2).join("\n");
    assert!(
        report.contains("crates/app/src/lib.rs - run_game (line 40)"),
        "{report}"
    );
}

#[test]
fn the_report_names_listed_and_unlisted_failures() {
    let ledger = ledger(SOUND_CPU);
    let jobs = [
        judged(&[("browser-chromium", "perf:cpu_ms")]),
        job("fmt", 2, true),
    ];
    let warnings = report(&ledger, &jobs, 1);
    assert_eq!(warnings.len(), 2);
    assert!(
        warnings[0].contains("attempt 1 failed on listed flakes"),
        "{warnings:?}"
    );
    assert!(warnings[0].contains("ticket 2068"), "{warnings:?}");
    assert!(warnings[1].contains("`fmt` failed"), "{warnings:?}");
    assert!(warnings[1].contains("second sighting"), "{warnings:?}");
}

#[test]
fn jobs_are_loaded_with_their_logs_and_matrix() {
    let dir = std::env::temp_dir().join(format!("xtask-flaky-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.log"), "Z test x ... FAILED\n").unwrap();
    std::fs::write(
        dir.join("m.json"),
        r#"{"cells": [{"platform": "a", "check": "b", "mandatory": true, "status": "failed"}]}"#,
    )
    .unwrap();
    let failures = dir.join("f.json");
    std::fs::write(
        &failures,
        serde_json::json!([
            {"name": "test", "id": 1, "conclusion": "failure", "log": dir.join("t.log"),
             "steps": [{"name": "Set up", "conclusion": "success"}, {"name": "Test", "conclusion": "failure"}]},
            {"name": JUDGE, "id": 2, "conclusion": "failure", "matrix": dir.join("m.json")},
            {"name": "fmt", "id": 3, "conclusion": "success", "steps": []},
            {"name": "site", "id": 4, "conclusion": null},
        ])
        .to_string(),
    )
    .unwrap();
    let jobs = load_jobs(&failures).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(jobs[0].failed_tests, vec!["x"]);
    assert_eq!(jobs[0].log, "Z test x ... FAILED\n");
    assert_eq!(jobs[0].failed_step.as_deref(), Some("Test"));
    assert_eq!(jobs[1].matrix_cells, Some(vec![("a".into(), "b".into())]));
    assert_eq!(
        (jobs[1].log.as_str(), jobs[1].failed_step.as_deref()),
        ("", None)
    );
    assert!(jobs[0].failed && jobs[1].failed && !jobs[2].failed && !jobs[3].failed);
}

/// Run 49143118047's first attempt, as the jobs API gave it with its steps:
/// the Windows sound gate's runner was lost in its endpoint move, which left
/// no log (`BlobNotFound`) and that step with no conclusion. A `Step` entry
/// re-runs it; with none, nothing is re-run. (4009 has since fixed that
/// flake, so the checked-in ledger lists it no more.)
#[test]
fn a_lost_runner_of_ci_is_rerun_by_its_step_entry() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/flaky/run-49143118047-attempt-1.json");
    let jobs = load_jobs(&fixture).unwrap();
    let windows = jobs
        .iter()
        .find(|j| j.name == "sound-parity / sound-parity-windows")
        .unwrap();
    assert_eq!(
        windows.failed_step.as_deref(),
        Some("Move the default endpoint while music streams")
    );
    let entry = r#"(
        cell: Step(job: "sound-parity / sound-parity-windows", step: "Move the default endpoint while music streams"),
        ticket: "4009", seen: "2026-12-11", rate: (failed: 3, runs: 60), runs: ["49143118047"],
    )"#;
    let (decision, notes) = rerun(&ledger(entry), &jobs, 1);
    assert_eq!(decision, Rerun::Failed, "{notes:?}");
    let (decision, notes) = rerun(&ledger(""), &jobs, 1);
    assert_eq!(decision, Rerun::None);
    assert!(
        notes[0].contains("no entry for its step `Move the default endpoint while music streams`"),
        "{notes:?}"
    );
}

/// A run for [`runs_folder`]: its id, its `jobs.json`, and its jobs' logs by
/// job id.
type RunFixture<'a> = (u64, serde_json::Value, &'a [(u64, &'a str)]);

/// Folders of runs, as the sightings workflow writes them: each
/// `<run>/jobs.json` with its logs.
fn runs_folder(name: &str, runs: &[RunFixture<'_>]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-sightings-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (run, jobs, logs) in runs {
        let folder = dir.join(run.to_string());
        std::fs::create_dir_all(&folder).unwrap();
        let mut jobs = jobs.clone();
        for (id, log) in *logs {
            let path = folder.join(format!("{id}.log"));
            std::fs::write(&path, log).unwrap();
            let job = jobs
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|j| j["id"] == *id)
                .unwrap();
            job["log"] = serde_json::json!(path);
        }
        std::fs::write(folder.join("jobs.json"), jobs.to_string()).unwrap();
    }
    dir
}

#[test]
fn sightings_list_an_unlisted_cell_seen_twice_and_fail_until_it_is_listed() {
    let lost = |id: u64| {
        serde_json::json!({"name": "sound / windows", "id": id, "conclusion": "failure", "steps": [
            {"name": "Set up", "conclusion": "success"},
            {"name": "Move the endpoint", "conclusion": null},
        ]})
    };
    let ci_result =
        |id: u64| serde_json::json!({"name": "ci-result", "id": id, "conclusion": "failure"});
    let dir = runs_folder(
        "twice",
        &[
            (101, serde_json::json!([lost(1), ci_result(2)]), &[]),
            (
                102,
                serde_json::json!([lost(3), {"name": "test", "id": 4, "conclusion": "failure"}]),
                &[(4, "    FAIL [   0.1s] shuyi-cli::it net::once\n")],
            ),
            (
                103,
                serde_json::json!([{"name": "fmt", "id": 5, "conclusion": "success"}]),
                &[],
            ),
        ],
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let args = |summary: &Path| -> Vec<String> {
        [
            "sightings",
            "--runs",
            dir.to_str().unwrap(),
            "--days",
            "14",
            "--repo",
            "o/r",
            "--summary",
            summary.to_str().unwrap(),
        ]
        .map(String::from)
        .to_vec()
    };
    // `--runs` holds only the runs' folders: the summary goes beside it.
    let outside = dir.with_extension("md");
    assert_eq!(unreadable(&args(&outside)), None);
    let (errors, _) = run(&root, &args(&outside));
    let text = std::fs::read_to_string(&outside).unwrap();
    std::fs::remove_file(&outside).unwrap();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("1 cells failed in two runs or more"),
        "{errors:?}"
    );
    assert!(
        text.contains(
            "- step `Move the endpoint` of `sound / windows`: [101](https://github.com/o/r/actions/runs/101), [102](https://github.com/o/r/actions/runs/102)\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("first attempt failed and whose last attempt passed: 3."),
        "{text}"
    );
    assert!(
        text.contains("## Seen once\n\n- test `net::once` of `test`: [102]"),
        "{text}"
    );
    assert!(
        text.trim_end()
            .ends_with("*When CI fails but local passes*)."),
        "{text}"
    );

    // With the step listed, nothing is seen twice: the run passes, and the
    // test seen once is still reported.
    let runs = load_runs(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let listed = ledger(HANG);
    let found = sightings(&listed, &runs);
    assert_eq!(found.unlisted.len(), 1, "{found:?}");
    assert!(found.given_up.is_empty(), "{found:?}");
    let text = sightings_summary(&found, runs.len(), "o/r", 14);
    assert!(text.contains("None.\n"), "{text}");
    assert!(text.contains("test `net::once` of `test`"), "{text}");
    assert!(!text.contains("Work it with"), "{text}");
}

#[test]
fn a_sighting_is_a_matrix_cell_a_test_a_step_or_the_job() {
    let ledger = ledger(TEST);
    let mut tests = job("test", 1, true);
    tests.failed_tests = vec!["audio::tests::starts".into(), "a::b".into()];
    let runs = vec![(
        7,
        vec![
            judged(&[("linux", "old-new:latency_ms")]),
            tests,
            job("bench", 2, true),
            stepped("lint", "Deny"),
            job("ci-result", 3, true),
            // A retitle or a reservation fixes these with no commit.
            stepped("tickets", "Run ticket lint"),
            job("api", 5, true),
            job("fmt", 4, false),
        ],
    )];
    let cells: Vec<String> = sightings(&ledger, &runs)
        .unlisted
        .keys()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        cells,
        vec![
            "job `bench`",
            "test `a::b` of `test`",
            "cell `linux old-new:latency_ms`",
            "step `Deny` of `lint`",
        ]
    );
    // A matrix job that failed before its judge gives its step.
    let runs = vec![(
        8,
        vec![Job {
            failed_step: Some("Record".into()),
            ..judged(&[])
        }],
    )];
    let cells: Vec<String> = sightings(&ledger, &runs)
        .unlisted
        .keys()
        .map(ToString::to_string)
        .collect();
    assert_eq!(cells, vec![format!("step `Record` of `{JUDGE}`")]);
}

/// A macOS recording job's log ending as `capture.py` gives its runner up
/// (tickets 4228 and 4234): its warnings as job 155686569892 of calibration
/// run 50456622300 printed them (its step's command shortened), then the
/// annotation as GitHub's log keeps it, `##[error]runner given up: …`, its
/// title dropped.
fn given_up_log() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/flaky/runner-given-up.log");
    std::fs::read_to_string(path).unwrap()
}

/// A job that gives its runner up. The mechanism is every job's, so its
/// tests outlive the sound gate's, and name none of it.
const MAC: &str = "gate / record-macos";

#[test]
fn a_given_up_runners_line_is_read_as_the_log_keeps_it_or_as_printed() {
    let line = given_up(&given_up_log()).unwrap();
    assert!(
        line.starts_with("runner given up: this runner keeps losing frames: "),
        "{line}"
    );
    assert!(
        line.ends_with("run the job again on a fresh runner"),
        "{line}"
    );
    // As printed, untimestamped and coloured.
    assert_eq!(
        given_up("\u{1b}[31m::error title=runner given up::runner given up: gone\u{1b}[0m\n"),
        Some("runner given up: gone".to_string())
    );
    // Another error, an echo of the annotation in a script's text, the words
    // mid-line, or an annotation with another title: none.
    for log in [
        "2026-12-19T07:41:18.9534410Z ##[error]Process completed with exit code 1.\n",
        "2026-12-19T07:41:18.9Z \u{1b}[36;1m  echo \"::error title=runner given up::runner given up: x\"\u{1b}[0m\n",
        "2026-12-19T07:41:18.9Z note: runner given up: x\n",
        "::error title=pr-body::runner given up\n",
    ] {
        assert_eq!(given_up(log), None, "{log}");
    }
}

#[test]
fn a_job_that_gave_its_runner_up_is_rerun_once_with_no_entry() {
    let empty = ledger("");
    let mac = || Job {
        id: 30,
        ..logged(MAC, &given_up_log())
    };
    let (decision, notes) = rerun(&empty, &[mac(), job("ci-result", 31, true)], 1);
    assert_eq!(decision, Rerun::Failed, "{notes:?}");
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains(&format!(
            "re-running the failed jobs once: `{MAC}` gave its runner up, `runner given up: this runner keeps losing frames"
        )),
        "{notes:?}"
    );
    // Never on a later attempt.
    let (decision, notes) = rerun(&empty, &[mac()], 2);
    assert_eq!(decision, Rerun::None);
    assert!(
        notes[0].contains("attempt 2 is past the first") && notes[0].contains("gave its runner up"),
        "{notes:?}"
    );
    // Beside a listed flake of another job, both are re-run.
    let label = ledger(LABEL);
    let (decision, notes) = rerun(&label, &[mac(), job("api-label", 32, true)], 1);
    assert_eq!(decision, Rerun::Failed, "{notes:?}");
    // The re-run's report names it.
    let report = report(&label, &[mac()], 1);
    assert_eq!(report.len(), 1, "{report:?}");
    assert!(
        report[0].contains(&format!("attempt 1's `{MAC}` gave its runner up")),
        "{report:?}"
    );
}

#[test]
fn a_failed_test_beside_a_given_up_runner_is_a_real_failure() {
    let ledger = ledger("");
    let tested = logged(MAC, &format!("{}test a::b ... FAILED\n", given_up_log()));
    for attempt in [1, 2] {
        let (decision, notes) = rerun(&ledger, std::slice::from_ref(&tested), attempt);
        assert_eq!(decision, Rerun::None);
        assert!(
            notes[0].contains(&format!("test `a::b` of `{MAC}` not listed")),
            "{notes:?}"
        );
    }
    // Beside another job's unlisted failure, nothing is re-run either.
    let (decision, _) = rerun(
        &ledger,
        &[logged(MAC, &given_up_log()), job("fmt", 2, true)],
        1,
    );
    assert_eq!(decision, Rerun::None);
}

#[test]
fn sightings_count_given_up_runners_apart() {
    let mac = logged(MAC, &given_up_log());
    let runs = vec![
        (201, vec![mac.clone(), job("ci-result", 3, true)]),
        (202, vec![mac.clone(), job("bench", 2, true)]),
    ];
    let found = sightings(&ledger(""), &runs);
    assert_eq!(
        found.given_up.get(MAC),
        Some(&BTreeSet::from([201, 202])),
        "{found:?}"
    );
    let cells: Vec<String> = found.unlisted.keys().map(ToString::to_string).collect();
    assert_eq!(cells, vec!["job `bench`"]);
    let text = sightings_summary(&found, 2, "o/r", 14);
    assert!(text.contains("## Runners given up\n\n"), "{text}");
    assert!(
        text.contains(&format!(
            "- `{MAC}`: 2 ([201](https://github.com/o/r/actions/runs/201), [202](https://github.com/o/r/actions/runs/202))\n"
        )),
        "{text}"
    );
}

/// The jobs `flaky sightings` leaves out are ci.yml's jobs that read the
/// pull request's title (`scripts/pr-title.sh`), by their names.
#[test]
fn the_jobs_left_out_of_the_sightings_are_the_ones_that_read_the_pr() {
    let ci = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"),
    )
    .unwrap();
    let jobs = ci.split_once("\njobs:\n").unwrap().1;
    let mut reading = BTreeSet::new();
    let mut name = None;
    for line in jobs.lines() {
        let job_key = line.len() > 2
            && !line.starts_with("   ")
            && line.starts_with("  ")
            && line.trim_end().ends_with(':');
        if job_key {
            name = None;
        } else if let Some(n) = line.strip_prefix("    name: ") {
            name = Some(n.trim().to_string());
        } else if line.contains("scripts/pr-title.sh") {
            reading.insert(name.clone().expect("a job's name comes before its steps"));
        }
    }
    assert_eq!(
        reading,
        READS_THE_PR.iter().map(ToString::to_string).collect()
    );
}

/// The script that installs CI's tools, each named with its version.
const INSTALL_TOOL: &str = "scripts/install-tool.sh";

/// Every `cargo-nextest` a workflow's `scripts/install-tool.sh` line names
/// without `@<NEXTEST>`, as `file:line: why`.
fn unpinned_nextest(file: &str, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter_map(|(n, line)| {
            let at = line.find(INSTALL_TOOL)?;
            Some((n, &line[at + INSTALL_TOOL.len()..]))
        })
        .flat_map(|(n, tools)| {
            tools
                .split_whitespace()
                .filter(|tool| tool.split('@').next() == Some("cargo-nextest"))
                .filter(|tool| *tool != format!("cargo-nextest@{NEXTEST}"))
                .map(|tool| {
                    format!(
                        "{file}:{}: `{tool}` is not `cargo-nextest@{NEXTEST}`. \
                         To move the pin, read nextest's `nextest-runner/src/reporter/displayer/imp.rs` \
                         at the new version against `NEXTEST_FAILURES` and `SIGNALS` in flaky.rs, \
                         then move `NEXTEST` and every workflow together",
                        n + 1
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_workflow_installs_the_nextest_the_ledgers_parser_reads() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut errors = Vec::new();
    for entry in std::fs::read_dir(&root).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy();
        errors.extend(unpinned_nextest(&name, &text));
    }
    assert_eq!(errors, Vec::<String>::new());
    // The install whose logs the ledger reads: CI's `test` job. (How many
    // others there are changes.)
    let ci = std::fs::read_to_string(root.join("ci.yml")).unwrap();
    assert!(
        ci.contains(&format!("{INSTALL_TOOL} cargo-nextest@{NEXTEST}")),
        "ci.yml's `test` job installs nextest pinned"
    );

    let fixture = "      - run: echo\n      - run: echo\n      - run: bash scripts/install-tool.sh cargo-nextest\n      - run: bash scripts/install-tool.sh cargo-mutants@27.1.0 cargo-nextest@0.9.153\n      - run: bash scripts/install-tool.sh cargo-mutants@27.1.0\n";
    let errors = unpinned_nextest("x.yml", fixture);
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors[0].starts_with("x.yml:3: `cargo-nextest` is not"),
        "{errors:?}"
    );
    assert!(
        errors[1].starts_with("x.yml:4: `cargo-nextest@0.9.153`"),
        "{errors:?}"
    );
    assert!(errors[1].contains("displayer/imp.rs"), "{errors:?}");
}

/// Each line of a script or workflow that fetches a job's log with `gh api`
/// without `--allow-escape-sequences`, as `file:line`. CI's logs are
/// coloured, and `gh` refuses to write their escape sequences without it:
/// the log was lost, and with it every failed test the ledger reads
/// (ticket 3958).
fn colourless_log_fetches(file: &str, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.contains("gh api") && line.contains("/logs"))
        .filter(|(_, line)| !line.contains("--allow-escape-sequences"))
        .map(|(n, _)| format!("{file}:{}", n + 1))
        .collect()
}

#[test]
fn every_log_fetch_keeps_the_logs_colours() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut errors = Vec::new();
    let mut fetches = 0;
    for folder in ["scripts", ".github/workflows"] {
        for entry in std::fs::read_dir(root.join(folder)).unwrap() {
            let path = entry.unwrap().path();
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let name = format!("{folder}/{}", path.file_name().unwrap().to_string_lossy());
            fetches += text
                .lines()
                .filter(|l| l.contains("gh api") && l.contains("/logs"))
                .count();
            errors.extend(colourless_log_fetches(&name, &text));
        }
    }
    assert_eq!(
        errors,
        Vec::<String>::new(),
        "pass --allow-escape-sequences"
    );
    assert!(fetches >= 1, "scripts/flaky-failures.sh fetches the logs");
    assert_eq!(
        colourless_log_fetches(
            "x.sh",
            "ok\n  gh api \"repos/$r/actions/jobs/$id/logs\" > a\n"
        ),
        vec!["x.sh:2"]
    );
}

/// The binary whose tests the `ci` profile's overrides may name, and where
/// its modules live.
const CLI_IT: (&str, &str) = ("shuyi-cli::it", "crates/cli/tests/it");

/// What a nextest profile's override names that doesn't exist: each
/// `test(=a::b)` a `fn b` in `<dir>/a.rs`, each `test(/^a::prefix/)` a `fn`
/// starting with `prefix` there. A filter of another binary or another form
/// asks for this test to be taught it.
fn missing_override_tests(config: &str, read: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let value: toml::Table = toml::from_str(config).unwrap();
    let mut errors = Vec::new();
    let profiles = value.get("profile").and_then(toml::Value::as_table);
    for (profile, table) in profiles.into_iter().flatten() {
        let overrides = table.get("overrides").and_then(toml::Value::as_array);
        for filter in overrides
            .into_iter()
            .flatten()
            .filter_map(|o| o.get("filter")?.as_str())
        {
            let teach = |what: &str| {
                format!("profile `{profile}`: `{filter}`: {what}: teach this test the filter")
            };
            let binaries = calls(filter, "binary_id(");
            if binaries != [CLI_IT.0] {
                errors.push(teach("a binary other than `shuyi-cli::it`"));
                continue;
            }
            for test in calls(filter, "test(") {
                let (path, prefix) = if let Some(exact) = test.strip_prefix('=') {
                    (exact, false)
                } else if let Some(prefix) =
                    test.strip_prefix("/^").and_then(|t| t.strip_suffix('/'))
                {
                    (prefix, true)
                } else {
                    errors.push(teach(&format!("`test({test})`")));
                    continue;
                };
                let Some((module, name)) = path.rsplit_once("::").filter(|(m, n)| {
                    [*m, *n].iter().all(|w| {
                        !w.is_empty()
                            && w.split("::")
                                .all(|s| s.chars().all(|c| c == '_' || c.is_ascii_alphanumeric()))
                    })
                }) else {
                    errors.push(teach(&format!("`test({test})`")));
                    continue;
                };
                let file = format!("{}/{}.rs", CLI_IT.1, module.replace("::", "/"));
                let found = read(&file).is_some_and(|text| {
                    text.split("fn ").skip(1).any(|after| {
                        let word: String = after
                            .chars()
                            .take_while(|c| *c == '_' || c.is_ascii_alphanumeric())
                            .collect();
                        if prefix {
                            word.starts_with(name)
                        } else {
                            word == name
                        }
                    })
                });
                if !found {
                    errors.push(format!(
                        "profile `{profile}`: `test({test})` names no test in `{file}`: \
                         a renamed test leaves the override's group silently"
                    ));
                }
            }
        }
    }
    errors
}

/// The arguments of each `<call>…)` in a filter.
fn calls<'a>(filter: &'a str, call: &str) -> Vec<&'a str> {
    filter
        .match_indices(call)
        .filter(|(at, _)| !filter[..*at].ends_with(|c: char| c == '_' || c.is_ascii_alphanumeric()))
        .filter_map(|(at, _)| {
            let rest = &filter[at + call.len()..];
            rest.find(')').map(|end| &rest[..end])
        })
        .collect()
}

#[test]
fn the_ci_profiles_overrides_name_tests_that_exist() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read = |file: &str| std::fs::read_to_string(root.join(file)).ok();
    let config = std::fs::read_to_string(root.join(".config/nextest.toml")).unwrap();
    assert_eq!(missing_override_tests(&config, &read), Vec::<String>::new());
    assert!(config.contains("[[profile.ci.overrides]]"));

    let fixture = r"
[[profile.ci.overrides]]
filter = 'binary_id(shuyi-cli::it) & (test(=mcp::renamed) | test(/^preview::a_visitor_plays_hello_grid_/) | test(/^preview::gone_/))'
[[profile.ci.overrides]]
filter = 'binary_id(shuyi-core) & test(=a::b)'
[[profile.mutants.overrides]]
filter = 'binary_id(shuyi-cli::it) & test(~hello)'
";
    let errors = missing_override_tests(fixture, &read);
    assert_eq!(errors.len(), 4, "{errors:?}");
    assert!(
        errors[0].contains("`test(=mcp::renamed)` names no test in `crates/cli/tests/it/mcp.rs`"),
        "{errors:?}"
    );
    assert!(
        errors[1].contains("`test(/^preview::gone_/)` names no test"),
        "{errors:?}"
    );
    assert!(errors[2].contains("a binary other than"), "{errors:?}");
    assert!(
        errors[3].contains("`test(~hello)`: teach this test the filter"),
        "{errors:?}"
    );
}

/// The calibration table reads the jobs API's jobs as they come, steps and
/// all (`scripts/flaky-failures.sh` keeps the steps too).
#[test]
fn a_calibration_reads_jobs_with_their_steps() {
    let jobs: Vec<CalibrationJob> = serde_json::from_value(serde_json::json!([
        {"name": "gate (1) / judge", "conclusion": "success", "id": 3, "steps": [{"name": "Set up", "conclusion": "success"}]},
    ]))
    .unwrap();
    let table = calibration("gate", &jobs, Path::new("."), "abc").unwrap();
    assert!(table.contains("1 of 1 runs passed every job."), "{table}");
}

#[test]
fn a_calibration_table_counts_each_run_and_cell() {
    let dir = std::env::temp_dir().join(format!("xtask-calibration-{}", std::process::id()));
    for (n, status) in [(1, "passed"), (2, "failed"), (3, "failed")] {
        let run = dir.join(format!("gate-run-{n}"));
        std::fs::create_dir_all(&run).unwrap();
        std::fs::write(
            run.join("matrix.json"),
            format!(r#"{{"cells": [{{"platform": "a", "check": "b", "mandatory": true, "status": "{status}"}}]}}"#),
        )
        .unwrap();
    }
    let jobs: Vec<CalibrationJob> = serde_json::from_value(serde_json::json!([
        {"name": "runs", "conclusion": "success"},
        {"name": "gate (1) / record", "conclusion": "success"},
        {"name": "gate (1) / judge", "conclusion": "success"},
        {"name": "gate (2) / record", "conclusion": "success"},
        {"name": "gate (2) / judge", "conclusion": "failure"},
        {"name": "gate (3) / record", "conclusion": "success"},
        {"name": "gate (3) / judge", "conclusion": "failure"},
        {"name": "gate (4) / record", "conclusion": "failure"},
        {"name": "gate (4) / judge", "conclusion": "skipped"},
    ]))
    .unwrap();
    let table = calibration("gate", &jobs, &dir, "abc").unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(table.contains("4 runs of abc"), "{table}");
    assert!(
        table.contains("| 1 | success | success | none |"),
        "{table}"
    );
    assert!(
        table.contains("| 2 | failure | success | `a b` |"),
        "{table}"
    );
    assert!(
        table.contains("| 4 | skipped | failure | no matrix |"),
        "{table}"
    );
    assert!(table.contains("1 of 4 runs passed every job."), "{table}");
    assert!(table.contains("| `a b` | 2 in 4 | 2, 3 |"), "{table}");
    assert!(calibration("bench", &jobs, Path::new("."), "abc").is_err());
}

#[test]
fn what_a_subcommand_cannot_read_is_said_before_it_runs() {
    let read = |words: &[&str]| {
        super::unreadable(&words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>())
    };
    assert_eq!(read(&[]).as_deref(), Some("needs a subcommand"));
    assert_eq!(
        read(&["bogus"]).as_deref(),
        Some("unknown subcommand `bogus`")
    );
    assert_eq!(read(&["matrices", "x"]).as_deref(), Some("unexpected `x`"));
    assert_eq!(read(&["matrices"]), None);
    assert_eq!(
        read(&["calibration", "--job", "j"]).as_deref(),
        Some("needs --jobs")
    );
    assert_eq!(
        read(&["report", "--failures", "f", "--attempt", "x"]).as_deref(),
        Some("--attempt takes a number, not `x`")
    );
    assert_eq!(read(&["report", "--failures", "f", "--attempt", "2"]), None);
}
