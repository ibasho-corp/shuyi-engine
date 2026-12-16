# The agent eval

Nick set the engine's end goal on 2026-10-19
([`docs/decisions.md`](../docs/decisions.md), *the end goal*):

> The measure: an agent asked "make me a snake game with Shuyi Engine"
> makes it, with a web build, a Playdate build and the other targets, in
> under an hour and in few lines. Every new API is judged against it.

Real time waits for Visions of Shuyi's launch, so until then the eval
measures turn-based games. This folder holds what it measures with:
tasks, the words an agent gets and the checks its game must pass, and
reference solutions, graded the same way. A change to the engine that
breaks a reference shows. Each reference's lines over its template are
the first numbers of how few lines a game takes. A real agent runs the
tasks in CI, by hand and before each release, with its minutes, tokens,
cost and lines kept (*The agent runs*, ticket 2525).

## A task

`tasks/<id>.ron`, read by `crates/xtask/src/eval/task.rs` (its types
document every field; an unknown field is refused):

- `prompt`: the words the agent gets, verbatim, and nothing else;
- `template` and `name`: the game it starts from, `shuyi new --template
  <template> --name <name>`, which is also the base its lines are
  counted over;
- `targets`: the target ids the `Targets` check checks;
- `checks`: `Gates`, `Check`, `Targets`, `Web`, `Export(<target>)`,
  `Responds(steps)`, `Replay` and `Scene(steps, has)`. Their steps are
  `Act("<action>")` and `Wait(<seconds>)`, passed to the contract as
  `--act` and `--wait`; never keys;
- `reference`: `Overlay("<folder>")`, only the files that differ from a
  fresh `shuyi new`, laid over one; `Project("<folder>")`, a whole
  project graded where it is; or `None`;
- `waits_for`: tickets it waits for. A task with any is listed, never
  graded;
- `unmeasured`: what of the end goal no check covers yet, with the
  tickets that would. An agent's own time against the hour isn't one:
  each run's record holds it as `agent_seconds`, the wall time less
  cargo's. `timed_out` is the wall clock's, at the task's
  `time_box_minutes`, cargo included: a run can time out with
  `agent_seconds` under the hour. A ticket named here or in `waits_for`
  that is done fails xtask's tests.

**A check reads only the contract.** Each verdict comes from a contract
answer or a cargo command's exit, and from what the prompt asks the game
to expose: its action names and its scene data. Never a reference's
files, types or screens, so any agent's game can pass. A prompt names
every fact a check reads (the actions, the screen it opens on, the
scene's data and its values).

To add a task, write its file here with its prompt and checks, and a
reference, or a `waits_for` naming the ticket that gives it one.

## The run line

An agent that runs alone (the release smoke test, the
`release-smoke-test` skill, and the agent runs of 2525) gets the
task's `prompt` verbatim, then one line of harness text, the same in every
run (`crates/xtask/src/eval/run_line.rs`, ticket 3951):

```powershell
cargo xtask eval-prompt evals/tasks/box-pushing.ron
```

It says how many minutes it has (the task's `time_box_minutes`), that no
one will answer its questions (decide, and note what it assumed in
`NOTES.md`), and
that what in the environment blocks it (an install, the network, a tool,
a credential, the docs) goes in `PROBLEMS.md` in its folder, the first
line the kinds that apply, comma-separated. The agent runs add its
spend cap.

Why: an unattended run holds the agent to a time box and a budget and
ends at its first question, so the agent is told them, as it would be
told by a person, rather than finding them out by being cut off. And a
run that failed because the MCP server didn't connect, or a docs page
was gone, must not look like one where the agent failed: its own report
says which. The task's words are what is measured, so they never change;
the run line is not part of the task.

The reports are not the game: the run moves `PROBLEMS.md` and `NOTES.md`
out of the game's folder before grading, and `eval-grade` leaves both out
of the lines anyway. `cargo xtask eval-problems <file>` prints its kinds (`install`,
`network`, `tool`, `credential`, `docs`, `other`; a word the list lacks
counts as `other`). The smoke test's log summarizes it under *Reported by
the agent*; the agent runs keep only the kinds, never the text.

## Grading

`eval-reference` grades a task's reference on fresh games, as CI does
on every pull request (the `eval` job):

```powershell
cargo xtask eval-reference box-pushing
```

```powershell
cargo xtask eval-reference --all
```

It makes two games with `shuyi new --template <template> --name <name>`
on this checkout: `target/eval/grade/<id>`, which an `Overlay` is laid
over (a `Project` is graded where it is), and `target/eval/base/<id>`,
the base; a plain template is made in `target/eval/template/<id>`, over
`target/eval/template-base/<id>`, and
no result folder may be under `target/eval/`. They build in `target/eval-build`, unless `CARGO_TARGET_DIR`
says where. It writes `eval-results/<id>.json` (`--out`). `--all`
grades every task with a reference that waits for nothing, lists the
ones that wait, and warns of a ticket they wait for that is done.
`--template-only` grades the plain template instead, on every check, to
show that a task's checks can fail. `--with-template` grades each task's
plain template after its reference, on `Check` and the `Scene` checks
alone, into `eval-template/<id>.json` (`--template-out`), and fails the
task unless `Check` passes on it and there is a `Scene` and every one
fails; `--out` and `--template-out` must be two folders. `--shard <i>/<n>` grades the `i`th of `n` shares of `--all`'s
tasks, dealt round-robin by id: CI grades them in three legs, each
`cargo xtask eval-reference --all --shard <i>/3 --with-template`, so a
new task joins a leg with no list to keep (ticket 3924). An overlay's `Cargo.toml` may name the
engine's crates only as the workspace's (`shuyi.workspace = true`):
`--engine-path` says where they are, and one that says so itself is
refused.

`eval-grade` grades any game, an agent's among them; `--base` names a
fresh `shuyi new --template <template> --name <name>` to count its lines
over:

```powershell
cargo xtask eval-grade evals/tasks/box-pushing.ron <game> --base target/eval/base/box-pushing
```

Both exit 0 when every check passed, 1 when one failed and 2 when one
couldn't be graded. A result holds each check's verdict, seconds and
why it failed, the lines added and removed and the files changed over
the base (builds, `dist/`, `Cargo.lock` and the agent's `PROBLEMS.md`
and `NOTES.md` left out), and what is
unmeasured. CI puts each task's checks passed, lines added and seconds
in each leg's summary, and uploads each leg's results as the artifact
`eval-results-<i>`.

**A `Project` reference counts only the files it has.** A whole project
is made apart from the template, and never had what the template gained
since (the skill pack's copy in `.claude/skills/`, its workflows, its
`AGENTS.md`): over a fresh `blank`, box-pushing would count them as
some 38,000 lines removed. So the base's files it lacks are left out,
and its result's `limits` says so. An agent's game starts from the
template, and `eval-grade` counts every file of the base.

`Export("linux")` builds only on Linux: elsewhere it fails with the
contract's `SH1003`. CI grades in the image the Linux export builds in,
so it builds there. A game made with `--engine-path` depends on this
checkout's crates by path, so its `cargo fmt --all --check` checks
theirs too.

## The agent runs

The "Agent eval" workflow (`.github/workflows/agent-eval.yml`, ticket
2525) has a real coding agent make each ready task (no `waits_for`), k
times, and keeps the numbers. It has no schedule: it runs when started by
hand, and at the release commit before the MVP and each minor or major
release, each task three times (`docs/releasing.md`, *Before a release*,
step 4; `docs/decisions.md`, `D-2026-12-14.14`). The agent is Claude Code on
Nick's subscription (`docs/decisions.md`, 2026-12-14): its token,
from `claude setup-token`, is the `agent-eval` environment's secret
`CLAUDE_CODE_OAUTH_TOKEN`, which only `main` may use. It runs on the
subscription, not API billing, and counts against the same usage limits
as Nick's own sessions; turn off the account's extra usage to be sure
nothing is ever billed. Never run `cargo xtask eval-run` on your
machine: it refuses outside CI.

**The budget** is `budget.ron`: the month's cap (`monthly_usd`), one run's
cap (`per_run_usd`, the agent's `--max-budget-usd`), k for a run by hand
that names none (`runs_per_task`, 1), the agents with their CLI's exact
version and model, and whether the numbers are published. The dollars are
Claude Code's own estimate of a run's cost: on a subscription they cap
how much of the plan the eval takes. `cargo xtask eval-plan` reserves
`per_run_usd` for each run while this UTC month's recorded cost plus what
is reserved stays within `monthly_usd`; a run with no cost (lost,
withheld, stopped before its result) counts `per_run_usd`. What it left
out is in the plan job's summary.

**A run**, `cargo xtask eval-run` in a bare `ubuntu:24.04` container
started with `--init`, whose first process reaps the agent's orphans.
Before the first run, `eval-agent` tries to write into `staging/` and
`upload/`, and `eval-run` fails if a file lands.

1. `shuyi new` makes the game at the commit under test, under
   `$RUNNER_TEMP/runs/<task>-<n>/`, with an empty home and its own
   `CARGO_HOME`, as a user's first build; a copy of it is the base its
   lines are counted over.
2. The agent gets the task's prompt, the run line and its spend cap,
   the MCP server's entry (`shuyi mcp install --dry-run`'s `.mcp.json`)
   and the project's own `CLAUDE.md` and skills, and runs as its own user,
   `eval-agent`, which may write only the game, its home and the cargo
   log. A `cargo` first on its `PATH` logs each call's start and end.
3. At the task's time box it gets SIGINT, and two minutes later its
   process group is killed; the run is `timed_out`.
4. Every process of `eval-agent` is killed (a zombie no longer runs, and
   isn't counted), its `PROBLEMS.md` and
   `NOTES.md` leave the game, and `eval-grade` grades it as `eval-agent`.
   Every process of the user is killed again. A grade that wrote either
   report back withholds the run.
5. `eval-run.json` is written. The game (less `target/` and `.git/`), the
   cargo log and the record are copied to `staging/`, which only the
   runner can write; the token is searched for in that copy, and the copy
   is renamed whole into `upload/`. A run whose copy holds the token keeps
   only a record the runner writes: `withheld`, its reason, and the file's
   path with the token marked `[key]`. The transcript and the reports
   never leave the runner.

The `record` job appends each `eval-run.json` to `results.json` on the
data branch `eval-results` (made on the first run, never merged), with a
`lost` entry for each planned run that has none, and writes
`summary.json` beside it.

**Start one by hand:** Actions, "Agent eval", Run workflow, on `main`,
with a task's id and a number of runs, or neither for every ready task
once each (`gh workflow run agent-eval.yml --ref main -f
task=tic-tac-toe -f runs=1`). Each run takes up to the task's hour of
the agent's work on the subscription.

**Reading `results.json`:** one entry a run. `grade` is `eval-grade`'s
result (`passed` of `total` checks, `lines_added`); `wall_seconds` runs
from the agent's start to its exit, `cargo_seconds` is the union of its
cargo calls (builds, tests and the engine's tools), `agent_seconds` the
rest; `tokens`, `cost_usd` and `turns` are the agent's own result's, and
`stopped_before_result` says it had none. `mcp_connected` and `problems`
(the kinds its `PROBLEMS.md` named) tell a run the environment failed
from one the agent failed. `agent_version` and `model` name what ran, so
a jump in the numbers can be traced to the model rather than the engine.
`summary.json` has per task, agent and ISO week the engine commits, agent
versions and models that ran, the runs, the passes, the pass rate over the
graded runs and the medians. The website's agent eval page shows it, a week
to a table, newest first (`site/fetch-eval.sh`, ticket 2884); `results.json`,
the transcripts and the reports are never published.

**A single run is indicative.** Agents are noisy: the same prompt passes
one week and fails the next. So a release's run makes each task three
times, the pass rate is what counts, and a week with one graded run is
marked `indicative`.
