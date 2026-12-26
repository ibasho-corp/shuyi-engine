//! Tests of the agent runs (ticket 2525): the budget, the plan,
//! Claude Code's stream, the cargo log, the MCP entry, the key search, the
//! records and the summary; and on Linux, whole runs with fakes for the
//! project maker, the agent and the grader. No test builds a game or
//! spends money.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::agent::{Adapter, Ask, ClaudeCode, Stream};
use super::budget::{Budget, Publish};
use super::date::Date;
use super::plan::{self, Ready};
use super::record;
use super::run::{self, Measured};
use super::run_line::Kind;
use super::task::Task;

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A temporary folder for one test, empty.
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-sched-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

const BUDGET: &str = r#"(
    monthly_usd: 100.0,
    per_run_usd: 25.0,
    runs_per_task: 3,
    agents: [(id: "claude-code", package: "@anthropic-ai/claude-code", version: "2.1.347", model: "m")],
    publish: Numbers,
)"#;

/// A stream as Claude Code writes it: its start, a message, its result.
const STREAM: &str = r#"{"type":"system","subtype":"init","model":"claude-opus-5-5","mcp_servers":[{"name":"shuyi","status":"connected"}]}
{"type":"assistant","message":{"content":[]}}
not json
{"type":"result","subtype":"success","total_cost_usd":1.25,"num_turns":7,"usage":{"input_tokens":100,"output_tokens":200,"cache_read_input_tokens":300,"cache_creation_input_tokens":400}}
"#;

fn budget() -> Budget {
    Budget::parse(BUDGET).unwrap()
}

fn ready() -> Vec<Ready> {
    ["a", "b"]
        .iter()
        .map(|id| Ready {
            id: (*id).to_owned(),
            minutes: 60,
        })
        .collect()
}

fn today() -> Date {
    Date::parse("2026-12-14").unwrap()
}

#[test]
fn the_budget_of_the_repository_reads() {
    let budget = Budget::read(&root().join("evals/budget.ron")).unwrap();
    assert_eq!(budget.publish, Publish::Numbers);
    assert!(budget.agent("claude-code").is_some());
    assert!(super::agent::adapter("claude-code").is_some());
}

#[test]
fn a_budget_refuses_unknown_fields_and_wrong_values() {
    let unknown = BUDGET.replace("publish: Numbers,", "publish: Numbers, extra: 1,");
    assert!(Budget::parse(&unknown).is_err());
    let loose = BUDGET.replace("\"2.1.347\"", "\"latest\"");
    assert!(Budget::parse(&loose).unwrap_err().contains("not exact"));
    let short = BUDGET.replace("monthly_usd: 100.0", "monthly_usd: 10.0");
    assert!(Budget::parse(&short).is_err());
    let zero = BUDGET.replace("runs_per_task: 3", "runs_per_task: 0");
    assert!(Budget::parse(&zero).is_err());
}

#[test]
fn a_day_counts_its_weeks_as_iso_does() {
    for days in [-1000, 0, 365, 20_000, 20_801] {
        assert_eq!(Date::from_days(days).days(), days);
    }
    assert_eq!(Date::parse("2026-12-14").unwrap().iso_week(), "2026-W51");
    // 2027-01-01 is a Friday: its week is 2026's 53rd.
    assert_eq!(Date::parse("2027-01-01").unwrap().iso_week(), "2026-W53");
    assert_eq!(Date::parse("2025-12-29").unwrap().iso_week(), "2026-W01");
    assert_eq!(
        Date::parse("2026-12-14T03:00:00Z").unwrap().to_string(),
        "2026-12-14"
    );
    assert!(Date::parse("2026-13-01").is_none());
}

#[test]
fn the_plan_reserves_each_run_within_the_month() {
    let p = plan::plan(&budget(), &ready(), &[], today(), None, None).unwrap();
    // 100 a month at 25 a run: four of the six.
    assert_eq!(p.jobs.len(), 2);
    assert_eq!((p.jobs[0].runs, p.jobs[1].runs), (3, 1));
    assert_eq!(p.jobs[0].timeout, 3 * 60 + 30);
    assert_eq!(p.left_out.len(), 1);
    assert!(
        p.left_out[0].starts_with("b by claude-code: 2 of 3"),
        "{:?}",
        p.left_out
    );
    let matrix = p.matrix();
    assert_eq!(matrix["include"][0]["package"], "@anthropic-ai/claude-code");
    assert_eq!(matrix["include"][1]["runs"], 1);
}

#[test]
fn the_plan_counts_this_months_costs_and_runs_without_one_at_the_cap() {
    let results = vec![
        json!({ "date": "2026-12-01", "cost_usd": 10.0 }),
        // Lost and withheld runs, and one with no result: 25 each.
        json!({ "date": "2026-12-02", "lost": true }),
        json!({ "date": "2026-12-03", "withheld": true, "reason": "key found" }),
        json!({ "date": "2026-12-04", "cost_usd": null }),
        // Last month's.
        json!({ "date": "2026-11-30", "cost_usd": 90.0 }),
    ];
    assert!((plan::month_cost(&results, today(), 25.0) - 85.0).abs() < 1e-9);
    let p = plan::plan(&budget(), &ready(), &results, today(), Some("a"), Some(1)).unwrap();
    assert_eq!(p.jobs, []);
    assert_eq!(p.left_out.len(), 1);
}

#[test]
fn the_plan_refuses_a_k_past_the_job_limit_and_a_task_that_waits() {
    let err = plan::plan(&budget(), &ready(), &[], today(), None, Some(6)).unwrap_err();
    assert!(err.contains("390 minutes"), "{err}");
    assert!(plan::plan(&budget(), &ready(), &[], today(), None, Some(5)).is_ok());
    assert!(plan::plan(&budget(), &ready(), &[], today(), Some("platformer"), None).is_err());
}

#[test]
fn the_ready_tasks_leave_out_those_that_wait() {
    let ready = plan::ready_tasks(&root().join("evals/tasks")).unwrap();
    let ids: Vec<&str> = ready.iter().map(|r| r.id.as_str()).collect();
    assert!(ids.contains(&"tic-tac-toe"), "{ids:?}");
    assert!(!ids.contains(&"platformer"), "{ids:?}");
}

#[test]
fn the_plans_options_read_empty_inputs_as_none() {
    let args: Vec<String> = ["--results", "r.json", "--task", "", "--runs", ""]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    let options = plan::Options::parse(&args).unwrap();
    assert_eq!((options.task, options.runs), (None, None));
}

#[test]
fn claude_codes_stream_reads_its_model_servers_cost_and_tokens() {
    let stream = ClaudeCode.read(STREAM);
    assert_eq!(stream.model.as_deref(), Some("claude-opus-5-5"));
    assert!(stream.connected("shuyi"));
    let result = stream.result.unwrap();
    assert_eq!(result.cost_usd, Some(1.25));
    assert_eq!(result.turns, Some(7));
    let t = result.tokens;
    assert_eq!(t.input + t.output + t.cache_read + t.cache_write, 1000);
    assert_eq!(result.tokens.cache_write, 400);
    let cut = ClaudeCode.read(STREAM.lines().next().unwrap());
    assert!(cut.result.is_none());
}

#[test]
fn claude_codes_command_line_asks_nothing_and_caps_the_spend() {
    let servers = vec!["shuyi".to_owned()];
    let args = ClaudeCode.args(&Ask {
        message: "Make me a game.",
        model: "claude-opus-5-5",
        per_run_usd: 25.0,
        mcp_config: Path::new("/tmp/mcp.json"),
        servers: &servers,
    });
    let line = args.join(" ");
    assert!(
        line.starts_with("-p Make me a game. --model claude-opus-5-5 --max-budget-usd 25.00"),
        "{line}"
    );
    assert!(line.contains("--permission-mode acceptEdits"), "{line}");
    assert!(line.contains("--permission-prompts none"), "{line}");
    assert!(
        line.contains("Bash,Edit,Write,WebFetch,WebSearch,mcp__shuyi"),
        "{line}"
    );
    assert!(
        !line.contains("bypassPermissions") && !line.contains("--bare"),
        "{line}"
    );
    assert_eq!(ClaudeCode.key(), "CLAUDE_CODE_OAUTH_TOKEN");
}

#[test]
fn cargo_seconds_count_overlapping_calls_once() {
    let s = 1_000_000_000_u128;
    let log = format!(
        "{} {} shuyi web\n{} {} build\n{} {} test\nbroken line\n",
        10 * s,
        20 * s,
        12 * s,
        15 * s,
        30 * s,
        32 * s
    );
    assert!((run::cargo_seconds(&log) - 12.0).abs() < 1e-9);
    assert!(run::cargo_seconds("").abs() < 1e-9);
}

#[test]
fn the_mcp_entry_is_the_dry_runs_mcp_json_part_alone() {
    let out = "mcp install: would write .mcp.json (Claude Code):\n\
               {\n  \"mcpServers\": {\n    \"shuyi\": {\"command\": \"cargo\", \"args\": [\"shuyi\", \"mcp\"]}\n  }\n}\n\
               mcp install: would write .claude/settings.json (Claude Code):\n\
               {\"env\": {\"MCP_TIMEOUT\": \"300000\"}}\n";
    let (text, servers) = run::mcp_config(out, None).unwrap();
    assert_eq!(servers, ["shuyi"]);
    let json: Value = serde_json::from_str(&text).unwrap();
    assert!(json.get("env").is_none() && json["mcpServers"]["shuyi"].is_object());
    let set_up = "mcp install: .mcp.json (Claude Code) is set up already\n";
    let existing = r#"{"mcpServers": {"shuyi": {}}}"#;
    assert_eq!(
        run::mcp_config(set_up, Some(existing)).unwrap().1,
        ["shuyi"]
    );
    assert!(run::mcp_config(set_up, None).is_err());
}

#[test]
fn the_first_message_is_the_prompt_the_run_line_and_the_cap() {
    let task = Task::read(&root().join("evals/tasks/tic-tac-toe.ron")).unwrap();
    let message = run::first_message(&task, 25.0);
    assert!(message.starts_with(&super::run_line::first_message(&task)));
    assert!(message.ends_with("\nYou may spend about 25.00 US dollars; the run stops there."));
}

#[test]
fn the_agents_container_has_a_first_process_that_reaps() {
    let workflow = fs::read_to_string(root().join(".github/workflows/agent-eval.yml")).unwrap();
    let run_job = workflow
        .split("\n  run:\n")
        .nth(1)
        .and_then(|rest| rest.split("\n  record:\n").next())
        .expect("agent-eval.yml has a run job before its record job");
    assert!(
        run_job.contains("\n      options: --init\n"),
        "the run job's container needs `options: --init`"
    );
}

#[test]
fn eval_run_starts_only_in_ci() {
    assert_eq!(run::refusal(None), Some(run::CI_ONLY));
    assert_eq!(run::refusal(Some("false")), Some(run::CI_ONLY));
    assert_eq!(run::refusal(Some("true")), None);
}

fn measured() -> Measured {
    Measured {
        task: "t".to_owned(),
        run: 2,
        date: "2026-12-14".to_owned(),
        engine: "abc".to_owned(),
        agent: "claude-code".to_owned(),
        agent_version: "2.1.347 (Claude Code)".to_owned(),
        model: "m".to_owned(),
        server: "shuyi".to_owned(),
        timed_out: false,
        wall_seconds: 100.0,
        cargo_seconds: 40.0,
        problems: vec![Kind::Network, Kind::Tool],
    }
}

#[test]
fn a_record_holds_every_field() {
    let stream = ClaudeCode.read(STREAM);
    let grade = json!({ "passed": 2, "total": 2, "lines_added": 9 });
    let r = run::record(&measured(), &stream, Some(&grade));
    for field in [
        "task",
        "run",
        "date",
        "engine",
        "agent",
        "agent_version",
        "model",
        "mcp_connected",
        "timed_out",
        "wall_seconds",
        "cargo_seconds",
        "agent_seconds",
        "turns",
        "tokens",
        "cost_usd",
        "stopped_before_result",
        "problems",
        "grade",
    ] {
        assert!(r.get(field).is_some(), "{field}");
    }
    assert_eq!(r["agent_seconds"], 60.0);
    assert_eq!(r["problems"], json!(["network", "tool"]));
    assert_eq!(r["stopped_before_result"], false);
    assert_eq!(r["tokens"]["cache_read"], 300);
    let none = run::record(&measured(), &Stream::default(), None);
    assert_eq!(none["stopped_before_result"], true);
    assert!(none["cost_usd"].is_null() && none["grade"].is_null() && none["tokens"].is_null());
}

#[test]
fn the_key_search_names_the_file_never_the_value() {
    let dir = temp("key");
    let key = "sk-ant-oat01-fakefakefake";
    fs::create_dir_all(dir.join("game/src")).unwrap();
    fs::write(dir.join("game/src/main.rs"), "fn main() {}").unwrap();
    assert_eq!(run::find_key(&dir, key).unwrap(), None);
    assert_eq!(run::find_key(&dir, "").unwrap(), None);
    fs::write(
        dir.join("game/src/lib.rs"),
        format!("const K: &str = \"{key}\";"),
    )
    .unwrap();
    assert_eq!(
        run::find_key(&dir, key).unwrap().as_deref(),
        Some("game/src/lib.rs")
    );
    let r = run::withheld(&measured(), run::KEY_FOUND, Some("game/src/lib.rs"), key);
    assert_eq!(
        (r["withheld"].clone(), r["path"].clone()),
        (json!(true), json!("game/src/lib.rs"))
    );

    fs::remove_file(dir.join("game/src/lib.rs")).unwrap();
    fs::write(dir.join("game").join(key), "nothing").unwrap();
    let path = run::find_key(&dir, key).unwrap().unwrap();
    let r = run::withheld(&measured(), run::KEY_FOUND, Some(&path), key);
    assert_eq!(r["path"], "game/[key]");
    assert!(!r.to_string().contains(key));
}

fn planned() -> Value {
    json!({ "include": [{ "task": "t", "runs": 3, "agent": "claude-code", "model": "m", "timeout": 210 }] })
}

#[test]
fn eval_record_adds_a_lost_entry_for_each_planned_run_with_none() {
    let runs = vec![json!({ "task": "t", "agent": "claude-code", "run": 2 })];
    let all = record::with_lost(runs, &planned(), today());
    assert_eq!(all.len(), 3);
    let lost: Vec<u64> = all
        .iter()
        .filter(|r| r["lost"] == true)
        .map(|r| r["run"].as_u64().unwrap())
        .collect();
    assert_eq!(lost, [1, 3]);
    assert_eq!(all[1]["date"], "2026-12-14");
}

#[test]
fn the_summary_has_pass_rates_and_medians_per_task_and_week() {
    let run = |n: u32, passed: u32, cost: f64, lines: u32| {
        json!({ "task": "t", "agent": "claude-code", "run": n, "date": "2026-12-14",
            "engine": "abc", "agent_version": format!("2.{}", n % 2), "model": "m",
            "wall_seconds": 600.0 * f64::from(n), "cargo_seconds": 60.0, "cost_usd": cost,
            "tokens": { "input": 1, "output": 2, "cache_read": 3, "cache_write": 4 },
            "grade": { "passed": passed, "total": 3, "lines_added": lines } })
    };
    let results = vec![
        run(1, 3, 1.0, 10),
        run(2, 2, 3.0, 30),
        run(3, 3, 2.0, 20),
        json!({ "task": "t", "agent": "claude-code", "run": 4, "date": "2026-12-15", "lost": true }),
        json!({ "task": "t", "agent": "claude-code", "run": 1, "date": "2026-12-21",
            "grade": { "passed": 1, "total": 1, "lines_added": 5 } }),
    ];
    let summary = record::summary(&results);
    let weeks = summary.as_array().unwrap();
    assert_eq!(weeks.len(), 2);
    let w = &weeks[0];
    assert_eq!(w["week"], "2026-W51");
    assert_eq!(w["engines"], json!(["abc"]));
    assert_eq!(w["agent_versions"], json!(["2.0", "2.1"]));
    assert_eq!(w["models"], json!(["m"]));
    assert_eq!(weeks[1]["engines"], json!([]));
    assert_eq!(
        (w["runs"].clone(), w["graded"].clone(), w["passes"].clone()),
        (json!(4), json!(3), json!(2))
    );
    assert!((w["pass_rate"].as_f64().unwrap() - 2.0 / 3.0).abs() < 1e-9);
    assert_eq!(w["lost"], 1);
    assert_eq!(w["indicative"], false);
    assert_eq!(w["median_minutes"], 20.0);
    assert_eq!(w["median_cargo_minutes"], 1.0);
    assert_eq!(w["median_cost_usd"], 2.0);
    assert_eq!(w["median_tokens"], 10.0);
    assert_eq!(w["median_lines_added"], 20.0);
    assert_eq!(weeks[1]["indicative"], true);
    assert_eq!(record::median(vec![4.0, 1.0]), Some(2.5));
    assert_eq!(record::median(Vec::new()), None);
}

#[test]
fn eval_record_appends_and_writes_the_summary() {
    let dir = temp("record");
    let one = dir.join("one.json");
    fs::write(
        &one,
        json!({ "task": "t", "agent": "claude-code", "run": 1, "date": "2026-12-14" }).to_string(),
    )
    .unwrap();
    let results = dir.join("results.json");
    fs::write(&results, "[]").unwrap();
    let args: Vec<String> = vec![
        results.to_string_lossy().into_owned(),
        "--planned".to_owned(),
        planned().to_string(),
        one.to_string_lossy().into_owned(),
    ];
    record::command(&args).unwrap();
    let all: Vec<Value> = serde_json::from_str(&fs::read_to_string(&results).unwrap()).unwrap();
    assert_eq!(all.len(), 3);
    assert!(dir.join(record::SUMMARY).is_file());
    record::command(&args).unwrap();
    let all: Vec<Value> = serde_json::from_str(&fs::read_to_string(&results).unwrap()).unwrap();
    assert_eq!(all.len(), 6);
}

#[test]
fn eval_plan_prints_the_matrix_and_its_count_for_the_repository() {
    let dir = temp("plan-command");
    let results = dir.join("results.json");
    fs::write(&results, "[]").unwrap();
    let args: Vec<String> = vec![
        "--results".to_owned(),
        results.to_string_lossy().into_owned(),
        "--task".to_owned(),
        "tic-tac-toe".to_owned(),
        "--runs".to_owned(),
        "1".to_owned(),
    ];
    let out = plan::command(&root(), &args).unwrap();
    let (matrix, count) = out.split_once('\n').unwrap();
    let matrix: Value = serde_json::from_str(matrix.strip_prefix("matrix=").unwrap()).unwrap();
    assert_eq!(matrix["include"][0]["task"], "tic-tac-toe");
    assert_eq!(count, "count=1");
    // No results file yet: no runs recorded.
    let missing: Vec<String> = vec![
        "--results".to_owned(),
        dir.join("none.json").to_string_lossy().into_owned(),
    ];
    assert!(
        plan::command(&root(), &missing)
            .unwrap()
            .starts_with("matrix=")
    );
}

#[test]
fn the_plans_options_and_results_refuse_what_they_cant_read() {
    let parse = |args: &[&str]| {
        plan::Options::parse(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
    };
    assert!(parse(&[]).unwrap_err().contains("--results"));
    assert!(parse(&["--results"]).unwrap_err().contains("needs a value"));
    assert!(
        parse(&["--results", "r", "--runs", "many"])
            .unwrap_err()
            .contains("not a count")
    );
    assert!(
        parse(&["--results", "r", "--what"])
            .unwrap_err()
            .contains("unexpected")
    );
    assert_eq!(
        parse(&["--results", "r", "--runs", "2"]).unwrap().runs,
        Some(2)
    );
    assert!(plan::results("{}").unwrap_err().contains("not an array"));
    assert_eq!(plan::results("  ").unwrap(), Vec::<Value>::new());
    assert!(plan::plan(&budget(), &ready(), &[], today(), None, Some(0)).is_err());
}

#[test]
fn the_plans_summary_names_what_it_left_out() {
    let p = plan::plan(&budget(), &ready(), &[], today(), None, None).unwrap();
    let summary = p.summary(&budget());
    assert!(
        summary.contains("Planned: 4 run(s), $100.00 reserved"),
        "{summary}"
    );
    assert!(summary.contains("Left out:"), "{summary}");
    assert!(
        summary.contains("- a by claude-code: 3 run(s)"),
        "{summary}"
    );
}

#[test]
fn eval_runs_and_records_options_are_read_or_refused() {
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    let ok = run::Options::parse(&args(&[
        "--task", "t", "--agent", "a", "--runs", "2", "--out", "o",
    ]))
    .unwrap();
    assert_eq!(
        (ok.task.as_str(), ok.agent.as_str(), ok.runs),
        ("t", "a", 2)
    );
    assert!(
        run::Options::parse(&args(&["--task", "t"]))
            .unwrap_err()
            .contains("--agent")
    );
    assert!(
        run::Options::parse(&args(&["--runs", "0"]))
            .unwrap_err()
            .contains("not a count")
    );
    assert!(
        run::Options::parse(&args(&["--out"]))
            .unwrap_err()
            .contains("needs a value")
    );
    assert!(
        run::Options::parse(&args(&["--else", "x"]))
            .unwrap_err()
            .contains("unexpected")
    );
    assert!(
        record::Options::parse(&args(&["r.json"]))
            .unwrap_err()
            .contains("--planned")
    );
    assert!(
        record::Options::parse(&args(&["--planned", "{}"]))
            .unwrap_err()
            .contains("results")
    );
    assert!(
        record::Options::parse(&args(&["r", "--x"]))
            .unwrap_err()
            .contains("unknown option")
    );
    assert_eq!(run::said("t", 2, "lost"), "eval-run: t run 2: lost");
}

#[test]
fn a_report_path_of_any_kind_is_seen() {
    let dir = temp("report-path");
    assert!(!run::has_report(&dir));
    fs::create_dir(dir.join("NOTES.md")).unwrap();
    assert!(run::has_report(&dir));
    assert_eq!(run::problems_in(&dir), []);
}

#[cfg(unix)]
mod linux {
    //! Whole runs with `sh` fakes in a temporary folder, the agent's user
    //! this one: the sweeps kill the fakes by their folder's path.

    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::Duration;

    use serde_json::Value;

    use super::super::agent::ClaudeCode;
    use super::super::run::process::{self, Ended, Setup, Tools};
    use super::super::run::{self, quote};
    use super::super::task::Task;
    use super::{STREAM, root, temp};

    const KEY: &str = "sk-ant-oat01-fake-key-2525";

    /// A run's folders: the fakes (`f`), the runner's temp (`t`).
    struct Bed {
        f: PathBuf,
        t: PathBuf,
        task: Task,
    }

    /// A fake program, written so it can run (`test_exe`, ticket 3931).
    fn write(path: &Path, text: &str) {
        crate::test_exe::write_executable(path, text.as_bytes(), 0o755);
    }

    fn q(path: &Path) -> String {
        quote(&path.to_string_lossy())
    }

    /// The fakes; `agent` gives the agent's script body from the fakes'
    /// folder (its `-p` message is `$2`), `grader` is the grader's (`$2`
    /// the game, `$6` the result).
    fn bed(name: &str, agent: &dyn Fn(&Path) -> String, grader: &str) -> Bed {
        let f = temp(&format!("{name}-fakes"));
        let t = temp(&format!("{name}-runner"));
        let src = f.join("src");
        fs::create_dir_all(src.join("src")).unwrap();
        fs::write(src.join("src/main.rs"), "fn main() {}\n").unwrap();
        fs::write(src.join("Cargo.toml"), "[package]\nname = \"t\"\n").unwrap();
        fs::write(f.join("stream.jsonl"), STREAM).unwrap();
        write(&f.join("realcargo"), "#!/bin/sh\nsleep 0.2\n");
        write(&f.join("child.sh"), "sleep 60\n");
        write(
            &f.join("agent.sh"),
            &format!(
                "if [ \"$1\" = --version ]; then echo '9.9.9 (fake)'; exit 0; fi\n\
                 printf '%s' \"$2\" > {msg}\n\
                 {agent}\n",
                msg = q(&f.join("message.txt")),
                agent = agent(&f),
            ),
        );
        write(&f.join("grader.sh"), grader);
        let mut task = Task::read(&root().join("evals/tasks/tic-tac-toe.ron")).unwrap();
        task.id = "t".to_owned();
        Bed { f, t, task }
    }

    /// The agent's usual work: an edit, a cargo call, the stream.
    fn works(f: &Path) -> String {
        format!(
            "echo '// edited' >> src/main.rs\ncargo build\ncat {}\n",
            q(&f.join("stream.jsonl"))
        )
    }

    const GRADES: &str = "printf '%s' '{\"passed\":3,\"total\":3,\"lines_added\":5}' > \"$6\"\n";

    fn tools(bed: &Bed) -> Tools {
        let f = bed.f.to_string_lossy().into_owned();
        let sh = |script: &str| {
            vec![
                "sh".to_owned(),
                bed.f.join(script).to_string_lossy().into_owned(),
            ]
        };
        Tools {
            maker: vec![
                "sh".to_owned(),
                "-c".to_owned(),
                format!("cp -r {} \"$1\"", q(&bed.f.join("src"))),
                "sh".to_owned(),
            ],
            mcp: vec![
                "printf".to_owned(),
                "mcp install: would write .mcp.json (Claude Code):\n{\"mcpServers\":{\"shuyi\":{}}}\n".to_owned(),
            ],
            agent: sh("agent.sh"),
            grader: sh("grader.sh"),
            cargo: bed.f.join("realcargo"),
            as_agent: Vec::new(),
            give: Vec::new(),
            share: Vec::new(),
            sweep: vec!["pkill".to_owned(), "-KILL".to_owned(), "-f".to_owned(), f.clone()],
            left: vec!["pgrep".to_owned(), "-f".to_owned(), f],
        }
    }

    fn setup(bed: &Bed, time_box: Duration) -> Setup<'_> {
        process::prepare(&bed.t).unwrap();
        Setup {
            task: &bed.task,
            task_file: root().join("evals/tasks/tic-tac-toe.ron"),
            adapter: &ClaudeCode,
            agent: "claude-code".to_owned(),
            model: "m".to_owned(),
            per_run_usd: 25.0,
            engine: "abc".to_owned(),
            checkout: root(),
            temp: bed.t.clone(),
            key: KEY.to_owned(),
            time_box,
            grace: Duration::from_secs(1),
            date: "2026-12-14".to_owned(),
            path: "/usr/bin:/bin".to_owned(),
            rustup_home: String::new(),
            agent_env: Vec::new(),
        }
    }

    fn uploaded(bed: &Bed) -> PathBuf {
        bed.t.join("upload/t-1")
    }

    fn record_of(bed: &Bed) -> Value {
        serde_json::from_str(&fs::read_to_string(uploaded(bed).join(run::RECORD)).unwrap()).unwrap()
    }

    fn nothing_left(bed: &Bed) -> bool {
        !Command::new("pgrep")
            .arg("-f")
            .arg(&bed.f)
            .status()
            .unwrap()
            .success()
    }

    #[test]
    fn the_real_tools_run_as_the_agents_user_and_sweep_it() {
        let tools = Tools::real(Path::new("/w"), &ClaudeCode, PathBuf::from("/c/cargo"));
        assert_eq!(tools.maker, ["/w/target/debug/shuyi", "new"]);
        assert_eq!(tools.grader, ["/w/target/debug/xtask", "eval-grade"]);
        assert_eq!(tools.agent, ["claude"]);
        assert!(tools.as_agent.join(" ").contains("--reuid=eval-agent"));
        assert_eq!(tools.share, ["chgrp", "eval-agent"]);
        assert_eq!(tools.sweep, ["pkill", "-KILL", "-u", "eval-agent"]);
        assert_eq!(tools.left, process::running(&["-u", "eval-agent"]));
    }

    /// Whether the `running` line, run, says `pid` runs.
    fn runs(pid: u32) -> bool {
        let line = process::running(&["-p", &pid.to_string()]);
        Command::new(&line[0])
            .args(&line[1..])
            .status()
            .unwrap()
            .success()
    }

    #[test]
    fn a_zombie_of_the_agents_user_is_not_left_running() {
        let mut sleeper = Command::new("sleep").arg("30").spawn().unwrap();
        assert!(runs(sleeper.id()));
        sleeper.kill().unwrap();
        // Killed and not yet waited for: a zombie, as an orphan is in a
        // container whose first process reaps nothing.
        std::thread::sleep(Duration::from_millis(300));
        let stat = Command::new("ps")
            .args(["-o", "stat=", "-p", &sleeper.id().to_string()])
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&stat.stdout).starts_with('Z'));
        assert!(!runs(sleeper.id()));
        sleeper.wait().unwrap();
        assert!(!runs(sleeper.id()));
    }

    #[test]
    fn a_write_of_the_agents_user_into_staging_or_upload_fails_the_run() {
        let bed = bed("fenced", &works, GRADES);
        process::prepare(&bed.t).unwrap();
        let mut tools = tools(&bed);
        // `env` runs the probe as this user, who owns the folders: the
        // write lands, as it would for an agent's user the mode let in.
        tools.as_agent = vec!["env".to_owned()];
        let why = process::fenced(&bed.t, &tools).unwrap_err();
        assert!(why.contains("staging/"), "{why}");
        assert!(!bed.t.join("staging/eval-agent-probe").exists());
        // A user the folders refuse: nothing is written.
        tools.as_agent = ["sh", "-c", "exit 1", "sh"].map(str::to_owned).to_vec();
        assert_eq!(process::fenced(&bed.t, &tools), Ok(()));
        // No second user: nothing to try.
        tools.as_agent.clear();
        assert_eq!(process::fenced(&bed.t, &tools), Ok(()));
    }

    #[test]
    fn the_real_cargo_is_the_first_on_path() {
        let dir = temp("find-cargo");
        assert_eq!(process::find_cargo(&dir.to_string_lossy()), None);
        fs::write(dir.join("cargo"), "").unwrap();
        let path = format!("/nowhere:{}", dir.display());
        assert_eq!(process::find_cargo(&path), Some(dir.join("cargo")));
    }

    #[test]
    fn eval_run_refuses_an_unknown_agent_or_task_and_one_that_waits() {
        let out = temp("refusals");
        let options = |task: &str, agent: &str| run::Options {
            task: task.to_owned(),
            agent: agent.to_owned(),
            runs: 1,
            out: out.clone(),
        };
        for (task, agent) in [
            ("tic-tac-toe", "nobody"),
            ("no-such-task", "claude-code"),
            ("platformer", "claude-code"),
        ] {
            let (code, why) = process::command(&root(), &options(task, agent)).unwrap_err();
            assert_eq!(code, run::REFUSED, "{task} {agent}: {why}");
        }
        assert!(!out.join("runs").exists());
    }

    #[test]
    fn a_run_that_finishes_uploads_its_game_its_log_and_every_field() {
        let reports = "printf 'network, tool\\nno network\\n' > PROBLEMS.md\necho assumed > NOTES.md\n\
                       mkdir levels\necho kept > levels/NOTES.md\necho 1 > levels/1.txt\necho 1 > levels/1.md\n";
        let bed = bed("finish", &|f| format!("{}{reports}", works(f)), GRADES);
        let setup = setup(&bed, Duration::from_secs(30));
        assert_eq!(process::run(&setup, &tools(&bed), 1), Ended::Uploaded);

        let r = record_of(&bed);
        assert_eq!(r["timed_out"], false);
        assert_eq!(r["mcp_connected"], true);
        assert_eq!(r["stopped_before_result"], false);
        assert_eq!(r["cost_usd"], 1.25);
        assert_eq!(r["agent_version"], "9.9.9 (fake)");
        assert_eq!(r["problems"], serde_json::json!(["network", "tool"]));
        assert_eq!(r["grade"]["passed"], 3);
        assert!(r["cargo_seconds"].as_f64().unwrap() >= 0.1, "{r}");
        let message = fs::read_to_string(bed.f.join("message.txt")).unwrap();
        assert_eq!(message, run::first_message(&bed.task, 25.0));

        let game = uploaded(&bed).join("game");
        assert!(
            fs::read_to_string(game.join("src/main.rs"))
                .unwrap()
                .contains("// edited")
        );
        for kept in ["levels/NOTES.md", "levels/1.txt", "levels/1.md"] {
            assert!(game.join(kept).is_file(), "{kept}");
        }
        for gone in ["PROBLEMS.md", "NOTES.md"] {
            assert!(!game.join(gone).exists(), "{gone}");
        }
        assert!(uploaded(&bed).join(run::CARGO_LOG).is_file());
        let dir = bed.t.join("runs/t-1");
        assert!(!dir.join(run::TRANSCRIPT).exists() && !dir.join("reports").exists());
        assert!(!bed.t.join("staging/t-1").exists());
        let mode = fs::metadata(bed.t.join("upload"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    #[test]
    fn a_run_past_its_box_is_timed_out_and_leaves_no_process() {
        let agent = |f: &Path| format!("trap '' INT\nsh {} &\nsleep 60\n", q(&f.join("child.sh")));
        let bed = bed("box", &agent, GRADES);
        let setup = setup(&bed, Duration::from_secs(1));
        let start = std::time::Instant::now();
        assert_eq!(process::run(&setup, &tools(&bed), 1), Ended::Uploaded);
        // The box (1 s) and the grace (1 s), not the agent's 60 s sleep:
        // the kill of its group reached it.
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            start.elapsed()
        );
        let r = record_of(&bed);
        assert_eq!(r["timed_out"], true);
        assert!(r["wall_seconds"].as_f64().unwrap() < 20.0, "{r}");
        assert_eq!(r["stopped_before_result"], true);
        assert!(r["cost_usd"].is_null());
        assert!(nothing_left(&bed));
    }

    #[test]
    fn a_found_key_withholds_the_run_and_names_the_file() {
        let bed = bed(
            "key",
            &|_| format!("printf '{KEY}' > src/secret.txt"),
            GRADES,
        );
        let setup = setup(&bed, Duration::from_secs(30));
        assert_eq!(
            process::run(&setup, &tools(&bed), 1),
            Ended::Withheld(run::KEY_FOUND.to_owned())
        );
        let r = record_of(&bed);
        assert_eq!(r["path"], "game/src/secret.txt");
        assert!(!uploaded(&bed).join("game").exists());
        assert!(!bed.t.join("runs/t-1").exists());
        assert!(run::find_key(&bed.t.join("upload"), KEY).unwrap().is_none());
    }

    #[test]
    fn a_file_named_after_the_key_is_named_key_in_the_record() {
        let bed = bed("keyname", &|_| format!("echo x > '{KEY}'"), GRADES);
        let setup = setup(&bed, Duration::from_secs(30));
        assert_eq!(
            process::run(&setup, &tools(&bed), 1),
            Ended::Withheld(run::KEY_FOUND.to_owned())
        );
        assert_eq!(record_of(&bed)["path"], "game/[key]");
    }

    #[test]
    fn a_report_written_during_the_grade_withholds_the_run() {
        let grader = format!("echo late > \"$2/NOTES.md\"\n{GRADES}");
        let bed = bed("late", &|_| "echo mine > NOTES.md".to_owned(), &grader);
        let setup = setup(&bed, Duration::from_secs(30));
        assert_eq!(
            process::run(&setup, &tools(&bed), 1),
            Ended::Withheld(run::REPORT_DURING_GRADE.to_owned())
        );
        let r = record_of(&bed);
        assert!(r["path"].is_null());
        assert!(!uploaded(&bed).join("game").exists());
    }

    #[test]
    fn a_grade_result_that_is_a_link_leaves_the_run_ungraded() {
        let bed = bed(
            "link",
            &|_| "true".to_owned(),
            "ln -s /etc/hostname \"$6\"\n",
        );
        let setup = setup(&bed, Duration::from_secs(30));
        assert_eq!(process::run(&setup, &tools(&bed), 1), Ended::Uploaded);
        assert!(record_of(&bed)["grade"].is_null());
    }

    #[test]
    fn a_process_left_after_the_sweep_stages_nothing() {
        let bed = bed("left", &|_| "true".to_owned(), GRADES);
        let setup = setup(&bed, Duration::from_secs(30));
        let mut tools = tools(&bed);
        tools.left = vec!["true".to_owned()];
        assert!(matches!(process::run(&setup, &tools, 1), Ended::Lost(_)));
        assert!(!uploaded(&bed).exists() && !bed.t.join("staging/t-1").exists());
    }

    #[test]
    fn a_child_in_its_own_session_is_killed_before_the_copy() {
        let late = |f: &Path| {
            write(
                &f.join("late.sh"),
                &format!("sleep 1\nprintf '{KEY}' > \"$1/late.txt\"\n"),
            );
            format!("setsid sh {} \"$PWD\" &", q(&f.join("late.sh")))
        };
        let bed = bed("setsid", &late, GRADES);
        let setup = setup(&bed, Duration::from_secs(30));
        let ended = process::run(&setup, &tools(&bed), 1);
        std::thread::sleep(Duration::from_secs(2));
        assert!(nothing_left(&bed));
        // Killed before it wrote, or its key found: never uploaded.
        assert!(
            run::find_key(&bed.t.join("upload"), KEY).unwrap().is_none(),
            "{ended:?}"
        );
    }

    #[test]
    fn a_copy_that_fails_part_way_uploads_nothing() {
        let is_root = Command::new("id")
            .arg("-u")
            .output()
            .unwrap()
            .stdout
            .starts_with(b"0");
        if is_root {
            // Root reads a file of mode 000: the copy can't be made to fail so.
            return;
        }
        let bed = bed(
            "copy",
            &|_| "echo x > locked.txt\nchmod 000 locked.txt".to_owned(),
            GRADES,
        );
        let setup = setup(&bed, Duration::from_secs(30));
        assert!(matches!(
            process::run(&setup, &tools(&bed), 1),
            Ended::Lost(_)
        ));
        assert!(!uploaded(&bed).exists() && !bed.t.join("staging/t-1").exists());
        let _ = fs::set_permissions(
            bed.t.join("runs/t-1/game/locked.txt"),
            fs::Permissions::from_mode(0o644),
        );
    }
}
