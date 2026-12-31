//! The reusable playtest workflow, `.github/workflows/playtest.yml`: what
//! one job runs, what several do, and its scripts over saved reports.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_norway::Value;

use super::{PlaytestInput, PlaytestOutput, brief, kept};
use crate::contract::Answer;
use crate::contract::fake::{Fake, FakePlaytest};

/// The condition of what runs only past one job.
const SPLIT: &str = "inputs.jobs != 1";

fn workflow() -> Value {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/playtest.yml");
    serde_norway::from_str(&fs::read_to_string(file).unwrap()).unwrap()
}

fn text<'v>(value: &'v Value, key: &str) -> &'v str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn steps<'v>(workflow: &'v Value, job: &str) -> &'v [Value] {
    workflow["jobs"][job]["steps"].as_sequence().unwrap()
}

/// The step `name` of the job `job`.
fn step<'v>(workflow: &'v Value, job: &str, name: &str) -> &'v Value {
    let mut steps = steps(workflow, job).iter();
    steps.find(|s| text(s, "name") == name).unwrap()
}

/// The steps of `job` that run with one job.
fn unsplit<'v>(workflow: &'v Value, job: &str) -> Vec<&'v Value> {
    let steps = steps(workflow, job).iter();
    steps.filter(|s| text(s, "if") != SPLIT).collect()
}

/// A step's name, or the action it uses without its commit.
fn called(step: &Value) -> &str {
    match text(step, "name") {
        "" => text(step, "uses").split('@').next().unwrap(),
        name => name,
    }
}

#[test]
fn one_job_runs_the_steps_it_always_ran() {
    let workflow = workflow();
    let inputs = &workflow["on"]["workflow_call"]["inputs"];
    assert_eq!(inputs["jobs"]["default"].as_u64(), Some(1));
    let names = |job: &str| -> Vec<&str> {
        let steps = unsplit(&workflow, job).into_iter();
        steps.map(called).collect()
    };
    assert_eq!(
        names("detect"),
        ["actions/checkout", "Classify changed files"]
    );
    assert_eq!(
        names("playtest"),
        [
            "actions/checkout",
            "A game in a subfolder with private files",
            "The private files",
            "Install the game's Rust",
            "Swatinem/rust-cache",
            "Install system packages",
            "Build",
            "Play every stage",
        ]
    );
    // It plays the caller's command, and no other job plays.
    let command = text(
        &step(&workflow, "playtest", "Play every stage")["env"],
        "COMMAND",
    );
    assert!(
        command.starts_with("${{ inputs.jobs == 1 && inputs.command || "),
        "{command}"
    );
    let play = text(&workflow["jobs"]["play"], "if");
    assert_eq!(
        play,
        format!("{SPLIT} && needs.detect.outputs.play == 'true'")
    );
    // The skipped `play` doesn't skip it, and a part that failed doesn't
    // either.
    assert_eq!(
        text(&workflow["jobs"]["playtest"], "if"),
        "needs.detect.outputs.play == 'true' && (inputs.jobs == 1 && !cancelled() || \
         inputs.jobs != 1 && always())"
    );
    let permissions: Value = serde_norway::from_str("contents: read").unwrap();
    assert_eq!(workflow["permissions"], permissions);
}

#[test]
fn each_part_is_built_as_the_one_job_is() {
    let workflow = workflow();
    let until_build = |job: &str| -> Vec<Value> {
        let steps = unsplit(&workflow, job);
        let build = steps.iter().position(|s| called(s) == "Build").unwrap();
        steps[..=build].iter().map(|&s| s.clone()).collect()
    };
    assert_eq!(until_build("play"), until_build("playtest"));
    for key in ["runs-on", "timeout-minutes", "defaults"] {
        let jobs = &workflow["jobs"];
        assert_eq!(jobs["play"][key], jobs["playtest"][key], "{key}");
    }
}

#[test]
fn no_script_holds_an_expression() {
    // Every input reaches a script through `env:`.
    let workflow = workflow();
    for job in ["detect", "play", "playtest"] {
        for step in steps(&workflow, job) {
            assert!(
                !text(step, "run").contains("${{"),
                "{job}: {}",
                called(step)
            );
        }
    }
}

/// Git's `bash`, never WSL's, on Windows.
fn bash() -> PathBuf {
    let git = || {
        let out = Command::new("git").arg("--exec-path").output().ok()?;
        let core = PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
        // `<Git>/mingw64/libexec/git-core`.
        Some(core.ancestors().nth(3)?.join("bin/bash.exe"))
    };
    let found = if cfg!(windows) { git() } else { None };
    found.unwrap_or_else(|| PathBuf::from("bash"))
}

/// Whether the workflow's scripts can run here: they need `bash` and `jq`,
/// which CI's Linux runners have.
fn script_tools() -> bool {
    let runs = |program: &Path| {
        let out = Command::new(program).arg("--version").output();
        out.is_ok_and(|out| out.status.success())
    };
    let there = runs(&bash()) && runs(Path::new("jq"));
    let must = cfg!(target_os = "linux") && std::env::var_os("CI").is_some();
    assert!(there || !must, "the workflow's scripts need bash and jq");
    if !there {
        eprintln!("skipped: the workflow's scripts need bash and jq on PATH");
    }
    there
}

/// A runner's folder, removed when dropped.
struct Runner(PathBuf);

/// What a script did: its exit code, its output, and what it added to the
/// job's summary and outputs.
#[derive(Debug, PartialEq, Eq)]
struct Ran {
    code: Option<i32>,
    said: String,
    summary: String,
    outputs: String,
}

impl Runner {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("shuyi-runner-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("playtest-parts")).unwrap();
        Self(dir)
    }

    /// Runs the script of `step`, with `env`, as GitHub's runner does.
    fn run(&self, step: &Value, env: &[(&str, &str)]) -> Ran {
        let at = |name: &str| self.0.join(name).to_string_lossy().replace('\\', "/");
        for file in ["summary", "outputs"] {
            fs::write(self.0.join(file), "").unwrap();
        }
        fs::write(self.0.join("script.sh"), text(step, "run")).unwrap();
        let out = Command::new(bash())
            .args(["--noprofile", "--norc", "-e", "script.sh"])
            .current_dir(&self.0)
            .env("RUNNER_TEMP", at("").trim_end_matches('/'))
            .env("GITHUB_STEP_SUMMARY", at("summary"))
            .env("GITHUB_OUTPUT", at("outputs"))
            .envs(env.iter().copied())
            .output()
            .unwrap();
        let read = |name: &str| fs::read_to_string(self.0.join(name)).unwrap();
        eprintln!("{}", String::from_utf8_lossy(&out.stderr));
        Ran {
            code: out.status.code(),
            said: String::from_utf8(out.stdout).unwrap(),
            summary: read("summary"),
            outputs: read("outputs"),
        }
    }

    /// Saves `answer` as a command that prints it and writes it to the
    /// file after `--report`: what the workflow runs in the game's place.
    fn command(&self, name: &str, answer: &Answer<Vec<PlaytestOutput>>) -> String {
        let said = answer.result.as_deref().map(brief).unwrap_or_default();
        fs::write(self.0.join(format!("{name}.txt")), said).unwrap();
        fs::write(self.0.join(format!("{name}.json")), answer.to_json()).unwrap();
        let script = format!(
            "echo \"$@\" > {name}.args\ncat {name}.txt\n\
             while [ \"$1\" != --report ]; do shift; done\n\
             cp {name}.json \"$2\"\nexit {}\n",
            answer.exit_code()
        );
        fs::write(self.0.join(format!("{name}.sh")), script).unwrap();
        format!("bash {name}.sh")
    }

    /// The arguments the command `name` was last given.
    fn args(&self, name: &str) -> String {
        fs::read_to_string(self.0.join(format!("{name}.args"))).unwrap()
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `answer` without its wall times, the one thing that two runs of the
/// same tries differ in.
fn timeless(mut answer: Answer<Vec<PlaytestOutput>>) -> Answer<Vec<PlaytestOutput>> {
    for output in answer.result.iter_mut().flatten() {
        output.seconds = 0.0;
        for played in &mut output.entrants {
            played.seconds_per_try = 0.0;
        }
    }
    answer
}

#[test]
fn three_jobs_end_as_one_does() {
    if !script_tools() {
        return;
    }
    let runner = Runner::new("three");
    let workflow = workflow();
    let judge = step(&workflow, "playtest", "Play every stage");
    let play = step(&workflow, "play", "Play a part of every stage");
    let gathered = step(&workflow, "playtest", "Every part gave its report");
    for (stages, code) in [(["cave", "hard hill"], 1), (["cave", "lake"], 0)] {
        let game = Fake {
            playtest: Ok(FakePlaytest {
                stages: stages.map(str::to_owned).to_vec(),
                ..FakePlaytest::default()
            }),
            ..Fake::default()
        };
        let asked = |part: Option<String>| PlaytestInput {
            every_stage: true,
            tries: Some(10),
            no_history: true,
            part: part.map(|p| p.parse().unwrap()),
            ..PlaytestInput::default()
        };
        let one = runner.command("one", &timeless(kept(&game, &runner.0, &asked(None))));
        let one = runner.run(judge, &[("COMMAND", &one), ("ALLOW_NO_PLAN", "false")]);

        // Each part's job passes, a floor missed or not.
        for nth in ["1", "2", "3"] {
            let part = kept(&game, &runner.0, &asked(Some(format!("{nth}/3"))));
            let command = runner.command("part", &part);
            let env = [
                ("COMMAND", command.as_str()),
                ("ALLOW_NO_PLAN", "false"),
                ("PART", nth),
                ("JOBS", "3"),
            ];
            assert_eq!(runner.run(play, &env).code, Some(0));
            assert!(
                runner
                    .args("part")
                    .starts_with(&format!("--part {nth}/3 --report "))
            );
            let file = format!("playtest-part-{nth}.json");
            fs::rename(
                runner.0.join(&file),
                runner.0.join("playtest-parts").join(&file),
            )
            .unwrap();
        }
        let all = runner.run(gathered, &[("JOBS", "3"), ("PLAYED", "success")]);
        assert_eq!((all.code, all.summary.as_str()), (Some(0), ""));

        let merge = PlaytestInput {
            merge: (1..=3)
                .map(|n| format!("playtest-parts/playtest-part-{n}.json"))
                .collect(),
            no_history: true,
            ..PlaytestInput::default()
        };
        let merged = runner.command("merged", &timeless(kept(&game, &runner.0, &merge)));
        // The command as the workflow's expression makes it.
        let command = text(&judge["env"], "COMMAND");
        let format = command.split("format('{0}").nth(1).unwrap();
        let format = format.split("', inputs.merge-command)").next().unwrap();
        let merged = format!("{merged}{format}");
        let split = runner.run(judge, &[("COMMAND", &merged), ("ALLOW_NO_PLAN", "false")]);
        let args = runner.args("merged");
        assert_eq!(args.matches("/playtest-part-").count(), 3, "{args}");
        assert!(args.starts_with("--merge "), "{args}");

        assert_eq!(split.code, Some(code), "{split:?}");
        assert_eq!(split, one);
        assert!(one.summary.contains("### the fake on cave\n"), "{one:?}");
    }
}

#[test]
fn a_part_with_no_report_fails_the_run_naming_it() {
    if !script_tools() {
        return;
    }
    let runner = Runner::new("gathered");
    let workflow = workflow();
    let gathered = step(&workflow, "playtest", "Every part gave its report");
    let give = |part: &str, report: &str| {
        let file = format!("playtest-parts/playtest-part-{part}.json");
        fs::write(runner.0.join(file), report).unwrap();
    };
    give("1", "{}");
    give("3", "");
    let ran = runner.run(gathered, &[("JOBS", "4"), ("PLAYED", "failure")]);
    assert_eq!(ran.code, Some(1));
    let errors: Vec<&str> = ran.said.lines().collect();
    assert_eq!(errors.len(), 3);
    for (error, part) in errors.iter().zip(["2", "3", "4"]) {
        let says = format!("::error title=Playtest broke::part {part} of 4 gave no report: ");
        assert!(error.starts_with(&says), "{error}");
    }
    let says = "Parts of 4 with no report: 2 3 4.\n";
    assert!(ran.summary.ends_with(says), "{}", ran.summary);
    // Every report, but a job that failed all the same.
    for part in ["2", "3", "4"] {
        give(part, "{}");
    }
    for played in ["failure", "cancelled", "skipped"] {
        let ran = runner.run(gathered, &[("JOBS", "4"), ("PLAYED", played)]);
        assert_eq!(ran.code, Some(1), "{played}");
        assert!(ran.said.contains(&format!("ended in {played}")));
    }
    let ran = runner.run(gathered, &[("JOBS", "4"), ("PLAYED", "success")]);
    assert_eq!(ran.code, Some(0));
}

#[test]
fn a_part_that_broke_fails_its_job_and_one_with_no_plan_may_pass() {
    if !script_tools() {
        return;
    }
    let runner = Runner::new("broke");
    let workflow = workflow();
    let play = step(&workflow, "play", "Play a part of every stage");
    let run = |command: &str, allow: &str| {
        let env = [
            ("COMMAND", command),
            ("ALLOW_NO_PLAN", allow),
            ("PART", "2"),
            ("JOBS", "3"),
        ];
        runner.run(play, &env)
    };
    let failed = |plan: &str, name: &str| {
        let game = Fake {
            playtest: Err(plan.to_owned()),
            ..Fake::default()
        };
        let input = PlaytestInput {
            part: Some("2/3".parse().unwrap()),
            ..PlaytestInput::default()
        };
        runner.command(name, &kept(&game, &runner.0, &input))
    };
    let broke = failed("50% broke\nat line 2", "broke");
    let no_plan = failed(
        &crate::game::unsupported("playtest", "playtest_plan"),
        "plan",
    );
    for (command, allow) in [(&broke, "true"), (&no_plan, "false")] {
        let ran = run(command, allow);
        assert_ne!(ran.code, Some(0), "{ran:?}");
        let says = "::error title=Playtest broke::part 2 of 3 broke (exit ";
        assert!(ran.said.starts_with(says), "{ran:?}");
    }
    let ran = run(&broke, "false");
    assert!(ran.said.ends_with("50%25 broke%0Aat line 2\n"), "{ran:?}");
    assert_eq!(run(&no_plan, "true").code, Some(0));
    // A command that writes no report.
    let ran = run("false", "true");
    assert_eq!(ran.code, Some(1));
    assert!(ran.said.contains("no report written"), "{ran:?}");
}

#[test]
fn the_parts_are_numbered_and_a_number_of_jobs_that_isnt_one_fails() {
    if !script_tools() {
        return;
    }
    let runner = Runner::new("numbered");
    let workflow = workflow();
    let number = step(&workflow, "detect", "Number the parts");
    let run = |jobs: &str, inputs: &str| runner.run(number, &[("JOBS", jobs), ("INPUTS", inputs)]);
    let ran = run("3", "a");
    assert_eq!(ran.code, Some(0));
    let (parts, key) = ran.outputs.trim_end().split_once('\n').unwrap();
    assert_eq!(parts, "parts=[1,2,3]");
    let key = key.strip_prefix("key=").unwrap();
    assert!(key.len() == 12 && key.chars().all(|c| c.is_ascii_hexdigit()));
    // Another call of the same run has other artifacts.
    assert!(!run("3", "b").outputs.contains(key));
    assert_eq!(run("256", "a").code, Some(0));
    for bad in ["0", "257", "-1", "2.5", "", "x"] {
        let ran = run(bad, "a");
        assert_eq!(ran.code, Some(1), "{bad}");
        assert_eq!(ran.outputs, "");
        assert!(ran.said.starts_with("::error::jobs: "), "{ran:?}");
    }
}
