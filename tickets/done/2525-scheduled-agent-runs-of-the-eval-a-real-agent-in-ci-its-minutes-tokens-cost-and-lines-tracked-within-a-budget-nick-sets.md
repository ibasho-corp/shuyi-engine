---
id: "2525"
title: "Agent runs of the eval: a real coding agent makes each task in CI, by hand and before each release, its minutes, tokens, cost, lines and checks tracked, within a budget Nick sets"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2524", "1133", "2513"]
nick_input: none
completed: 2026-12-14
---

# 2525 — Agent runs of the eval

> **Sprint of 2026-12-15:** the refusal outside CI (`GITHUB_ACTIONS` not `true`) stays for every mode but `--local`, and an acceptance test checks that `--local` runs outside CI while the others still refuse.


> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): add a local runner, `cargo xtask eval-run --local`, that launches the vendor's own CLI (Claude Code for now; Codex maybe later) with the person's own login on their machine, never an SDK on a subscription (decision of 2026-12-08), so a 720-minute box past GitHub's 360-minute job limit is possible (4005). Each run's log (tool calls, MCP calls against source reads, failures) is kept outside the checkout. **Results stay private** unless Nick says a run is good enough to show (decision of 2026-12-14).

> **Moved:** the sprint's local runner (`--local`) and its own refusal rule
> are 3992, a ticket of their own, as 2525 was done when they were
> added (its completion notes).

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8, and the 2D engines GameMaker and Defold. They all ship
tooling for coding agents, and none publishes how well an agent makes a
game with it. Engines track performance over time, like Bevy's compile
times, sizes and benchmarks (https://metrics.bevy.org); nobody tracks
agent results.

2524 gives the tasks, the grader and the reference solutions. It shows
that the checks can pass. It doesn't show that an agent passes them, in
how long, at what cost or in how many lines, which is what the end goal
says ([`docs/decisions.md`](../../docs/decisions.md), 2026-10-19: under
an hour, in few lines; "Every new API is judged against it"). This
ticket runs a real coding agent on each task, in CI, and
keeps the numbers, so a slide shows up within weeks instead of at
launch.

Each run costs API money: up to an hour of an agent's work per task per
run. Money is Nick's call (the `ask-nick` skill), and the 2026-10-20
entry in `docs/decisions.md` lists "how much the scheduled agent check
may spend" among the decisions left for later. So this ticket starts
with his answer.

Agent runs are noisy: the same prompt passes one week and fails the
next. So each task runs k times and the pass rate is kept; a single run
is labelled indicative; each result names the agent's version and the
model, so a jump in the numbers can be traced to the model rather than
the engine. A run's minutes are split into cargo's time (builds, tests
and the engine's tools) and the agent's own time, so the compile work
of 2009 shows in the number.

What exists (checked 2026-10-21):

- `.github/workflows/sonar-triage.yml` is a scheduled workflow
  (`schedule` and `workflow_dispatch`, a `concurrency` group,
  `permissions: {}` at the top), and every workflow pins its actions by
  commit SHA.
- `shuyi new` takes `--engine-rev <commit>`
  (`crates/cli/src/contract/new.rs`), so a project can depend on the
  engine as a user's game does, at the commit under test. From the
  engine's checkout it runs as `cargo shuyi new` (the alias in
  `.cargo/config.toml`).
- 2513 runs CI's `templates` job in a bare `container: ubuntu:24.04`.
  That image has no `git`, so `actions/checkout` downloads the commit
  without `.git`. 2524's grader needs `git` (`git rev-parse HEAD`,
  `git diff --no-index`).
- `crates/xtask/tests/cli.rs` runs the `xtask` binary
  (`CARGO_BIN_EXE_xtask`) and reads its exit code. The workspace
  forbids `unsafe` (edition 2024), so a test can't set an environment
  variable in its own process; it sets one on a child process. xtask
  already depends on `serde_norway`, which reads YAML.
- Claude Code's non-interactive mode (`claude -p`, read 2026-10-21 at
  https://code.claude.com/docs/en/headless and
  https://code.claude.com/docs/en/permission-modes):
  - `--output-format stream-json --verbose` prints one JSON event a
    line: a `system/init` event with the model and each MCP server's
    `status`, and a last `result` event with `total_cost_usd`, the
    usage and the session's metadata;
  - it takes `--model`, `--max-budget-usd`, `--mcp-config`,
    `--permission-mode`, `--allowedTools`, and `--permission-prompts
    none` (v2.1.259 or later), which denies whatever would ask;
  - on SIGINT it ends its turn; on SIGTERM it exits with 143 and keeps
    no result for the turn;
  - without `--bare` it loads the project's `CLAUDE.md`, skills, hooks
    and `.mcp.json`, and whatever is in `~/.claude`;
  - on Linux it refuses `bypassPermissions` (and
    `--dangerously-skip-permissions`) as root, and a container job runs
    as root.

  Read the pages again on the day: flags change.

## Nick input

**Decision** first, in one `ask-nick` round, in plain words with the
numbers:

1. **How much may it spend a month?** The session estimates one run's
   cost on the day (the model's published price times a typical hour's
   tokens) and offers three choices, for example: the two turn-based
   tasks once a month; once a week; once a week three times each, for a
   pass rate.
2. **Which agents?** Pick the first harness and provider (for example Claude Code, OpenAI's Codex
   CLI, Google's Gemini CLI or Cursor's CLI). Each additional adapter needs its
   own account, key and money, and gets a ticket of its own.
3. **May the results go on the website?** The numbers only (tasks, pass
   rate, minutes, cost, lines), or nothing public. The agents'
   transcripts are never published unless he says so.

His answers go in `docs/decisions.md` and in `evals/budget.ron`. If he
says no money, record it in `docs/decisions.md`, move this ticket to
`tickets/done/` with that in its completion notes, and the eval stays
the graded references of 2524 and 3421.

**Setup**, after the decision. These are Nick's alone:

1. In the chosen provider's console, make a
   workspace for the eval and create an API key in it. If the Console
   offers a spend limit per workspace on the day, set it to the monthly
   cap he chose; if not, the plan's own cap below is the only one, and
   the session tells him so.
2. In the repository on GitHub, Settings, Environments, New environment:
   name it `agent-eval`. Under "Deployment branches and tags" pick
   "Selected branches and tags" and add `main`. Add an environment
   secret for the chosen adapter's key: `CLAUDE_CODE_OAUTH_TOKEN`, from `claude setup-token`, for Claude Code on Nick's subscription (Q5).

The first adapter is chosen by Nick, not by this ticket's recommendation.
All Claude Code flags, event names, package names, paths and key variables
below are examples for that adapter; when another harness is chosen, use
its documented equivalents and preserve the same caps, isolation and tests.
The budget stores the actual model id for the chosen provider; ticket routing
continues to use the capability in tickets/README.md.

**Settled 2026-12-14** ([`docs/decisions.md`](../../docs/decisions.md),
*the agent eval runs Claude Code on Nick's subscription, by hand and before
each release, and its numbers go on the site*): the money question was answered on 2026-11-28,
"No token budget questions: the evals run on Nick's subscription"
(`D-2026-11-28.41`), so the runs use his Claude plan's token, not an API
key; the session set the caps in `evals/budget.ron` ($25 a run and $400
a month by Claude Code's own estimate). Nick picked the numbers on the
site (2884), Claude Code first with Codex off the critical path (3986),
and no schedule: the runs are started by hand, and before the MVP and
each minor or major release, each task three times (Q9). The workspace and its spend
limit of setup step 1 are an API account's, so they fall away; setup step
2 stays, with the secret `CLAUDE_CODE_OAUTH_TOKEN`.

## Open questions

- Q1 [product] May the results go on the website? | default: the numbers only | settled by nick: 2026-12-14: the agent eval runs Claude Code on Nick's subscription, by hand and before each release, and its numbers go on the site
- Q2 [product] Which agents? | default: Claude Code only | settled by nick: 2026-12-14: the agent eval runs Claude Code on Nick's subscription, by hand and before each release, and its numbers go on the site
- Q3 [product] How much may it spend a month? | default: an estimate and three choices | settled by doc: D-2026-11-28.41
- Q4 [technical] (needs Q3) The caps on a subscription | default: $25 a run and $400 a month by the agent's own estimate | settled by agent: evals/budget.ron
- Q9 [product] How often it runs on the subscription | default: by hand only until a run shows its use | settled by nick: 2026-12-14: the agent eval runs Claude Code on Nick's subscription, by hand and before each release, and its numbers go on the site
- Q5 [technical] (needs Q3) The agent's credential on a subscription | default: `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token`, in an environment cleared of `ANTHROPIC_API_KEY`, which would win | settled by agent: crates/xtask/src/eval/agent.rs
- Q6 [technical] Where the agent's user writes cargo's caches, as it can't write root's `CARGO_HOME` | default: a `CARGO_HOME` of its own in its home, the toolchain read from the shared `RUSTUP_HOME` | settled by agent: crates/xtask/src/eval/run/process.rs
- Q7 [fact] `shuyi new`'s arguments | default: `new <dir> --template <t>` | settled by doc: crates/cli/src/contract/new.rs:701
- Q8 [technical] When the run by hand happens, as `workflow_dispatch` and the environment need the workflow on `main` | default: after the merge, in 3987 | settled by agent: tickets/open/3987-agent-eval-first-run-by-hand.md

## Scope

**In:**
- **`evals/budget.ron`**, Nick's answers as data, read by
  `crates/xtask/src/eval/budget.rs` with `serde` and `ron`, as 2524's
  `task.rs` reads tasks (`deny_unknown_fields`): `monthly_usd`,
  `per_run_usd` (the agent's own cap for one run), `runs_per_task` (k),
  no `schedule` (Q9), `agents`
  (each: an id, the CLI's package and exact version, the model id), and
  `publish`.
- **`cargo xtask eval-plan --results <results.json> [--task <id>]
  [--runs <k>]`** (`crates/xtask/src/eval/plan.rs`), what one workflow
  run may spend:
  - lists the ready tasks in `evals/tasks/` (those with no
    `waits_for`), or the one named, each with k runs;
  - reserves `per_run_usd` for each run, in order, while this month's
    recorded cost (the UTC calendar month; a run with no `cost_usd`, or
    a lost one, counts `per_run_usd`) plus what is reserved stays within
    `monthly_usd`. The rest are left out;
  - refuses a k whose job would pass GitHub's 360-minute job limit (k
    times the box, plus 30);
  - prints the matrix for `$GITHUB_OUTPUT` (`{"include": [...]}`, each
    entry with `task`, `runs`, `timeout`, `agent`, `package`, `version`
    and `model`) and, for the step summary, the runs left out and why.
- **`cargo xtask eval-run --task <id> --agent <id> --runs <k> --out
  <dir>`** (`crates/xtask/src/eval/run.rs`):
  - refuses with exit code 2 unless `GITHUB_ACTIONS` is `true` ("agent
    runs spend money and run in CI only"), with no flag around it;
    refuses a task that waits (2524's `waits_for`);
  - its process code is `#[cfg(unix)]`. Elsewhere `eval-run` says it
    runs on Linux only, so the workspace still builds and lints on
    Nick's Windows machine;
  - the three outside programs (the project maker, the agent and the
    grader) are commands in one `Tools` value, which the CLI fills with
    the real ones; the time box and the grace before a kill are fields
    of the run's plan. So a test passes fakes and one-second limits;
  - for each run:
    1. makes a folder under `$RUNNER_TEMP`, outside the checkout, with
       an empty `HOME`. `RUSTUP_HOME` stays where the setup script put
       it (read only), so the toolchain is still found; the agent gets a
       `CARGO_HOME` of its own in its home, as its user can't write
       root's (Q6), and `CARGO_TARGET_DIR` is unset, so the game builds as
       a user's first build does. From the checkout, the built `shuyi
       new <run>/game --template <template> --name <name> --engine-rev
       <GITHUB_SHA>` (Q7), with the
       task's `template` and `name` (2524), so the game depends on the
       engine as a user's does and is named as its reference is; then a
       copy of `game` as the base for the line count;
    2. writes the MCP server's entry (1133) for Claude Code to a file
       and passes it with `--mcp-config`, so nothing asks. The entry
       comes from `mcp install --dry-run`, run in `game` with the
       checkout's `shuyi-cli` (`cargo shuyi` there would build the
       game's tools before the agent starts). That output isn't one
       JSON file: a line `mcp install: would write <file> (<agent>):`
       comes before each file, and Claude Code gets two, `.mcp.json`
       and `.claude/settings.json` (2545). Only the `.mcp.json` part
       goes in the file; the settings' `env.MCP_TIMEOUT` (5 minutes,
       `install::MCP_TIMEOUT`) goes in the agent's environment, so the
       server's cold first build isn't cut off at Claude Code's 30 s
       default. A test checks that the file parses as JSON and names
       the server. The skills are the ones `shuyi new` copied into the
       project (1134);
    3. writes a `cargo` wrapper into the run's `bin/` (from a string in
       `run.rs`, mode 755) and puts that folder first on `PATH`: a `sh`
       script that runs the real `cargo` (its path found before `PATH`
       changes) and appends a line `start end args` (`date +%s%N`) to
       `cargo.log`;
    4. runs the agent in `game` with the task's `prompt`, then the run
       line (3951: `eval::run_line::first_message`, the time box, that no
       one answers, `NOTES.md` for what it assumed and `PROBLEMS.md` for
       what in the environment blocks it) with one sentence more, its spend cap: "You may spend about
       <per_run_usd> US dollars; the run stops there." Nothing else. In
       its own process group (`CommandExt::process_group(0)`), as the
       run's own unprivileged user, `eval-agent` (made in the container
       with `useradd`, its `HOME` the run's empty one): it may write
       only `game`, its `HOME` and the run's `bin/` log, never
       `$RUNNER_TEMP/staging` or `$RUNNER_TEMP/upload`, which the runner
       (root) makes first, mode 700.
       For Claude Code: `claude -p <message> --model <model>
       --max-budget-usd <per_run_usd> --output-format stream-json
       --verbose --permission-mode acceptEdits --allowedTools
       "Bash,Edit,Write,WebFetch,WebSearch,mcp__<server>"
       --permission-prompts none --mcp-config <file>`, its stream into
       `agent.jsonl`, outside the folder that is uploaded. Not
       `bypassPermissions`: it is refused as root. Not `--bare`: a
       user's run reads the project's `CLAUDE.md` and skills, and the
       eval measures that. Only the agent's process gets the key's
       variable (`CLAUDE_CODE_OAUTH_TOKEN`, Q5), in an environment
       cleared of every other; `shuyi new` and the grader run
       without it;
    5. at `time_box_minutes`, sends SIGINT to the agent, and two minutes
       later kills its process group if it hasn't exited, so no build it
       started outlives it; the run is marked `timed_out`. Signals go
       through `sh -c` and the shell's own `kill`: the bare image may
       have no `/bin/kill`, and `libc::kill` needs `unsafe`;
    6. kills every process of `eval-agent` (`pkill -KILL -u eval-agent`
       through `sh -c`, checked gone with `pgrep -u eval-agent`), so
       nothing of the agent writes any more or runs during the grade;
       then moves the agent's reports, the two files the run line names
       in the game's folder (`PROBLEMS.md` and `NOTES.md` at its root,
       the two paths `eval-grade` leaves out of the lines), out of
       `game`, into `<run>/reports/` beside `agent.jsonl`. Only those
       two paths are reports: a file of either name deeper in the
       project (a `docs/NOTES.md`, a `levels/NOTES.md`) is the game's,
       counted, graded and uploaded like any other file; then makes a fresh folder for the grade's
       result, `$RUNNER_TEMP/grade/<run>` (root's create, which fails if
       it exists, then given to `eval-agent`). Then grades the project
       with the plain `PATH`, as `eval-agent` too (its checks run the
       agent's code), from the `xtask` the runner built before the agent
       started (`cargo build -p xtask`, run as root; `eval-agent` only
       reads and runs it, as `cargo xtask` would need to write the
       checkout's `target/`): `target/debug/xtask eval-grade
       evals/tasks/<id>.ron <run>/game --base <base> --out
       $RUNNER_TEMP/grade/<run>/eval-result.json`, the game's builds in
       its own `game/target/`
       (2524; it leaves both reports out of the lines too, 3951). The
       game's own code runs in the grade and could still change its own
       result, as in every grade of an agent's game: isolating the
       grade from it is 3977;
    7. writes `eval-run.json`, once step 8's kill has run and moved the
       grade's result out of `$RUNNER_TEMP/grade/<run>/eval-result.json`
       into `<run>/`: the grade, `task`, `run`, `date`,
       `engine` (the commit), `agent`, `agent_version` (`claude
       --version`), `model`, `mcp_connected` (the server's `status` in
       `system/init`), `timed_out`, `wall_seconds` (the agent's start to
       its exit), `cargo_seconds` (the union of the log's intervals, so
       a cargo call inside another, as when `cargo shuyi web` runs
       `cargo build`, counts once), `agent_seconds` (wall minus cargo,
       at least 0), `turns`, `tokens` (input, output, cache read and
       cache write, as the `result` event gives them), `cost_usd`
       (none when there is no `result` event), `stopped_before_result`
       (true when the stream has no final `result` event) and `problems`:
       the kinds the agent's `PROBLEMS.md` names on its first line,
       `eval::run_line::kinds` (3951), each one of the fixed list
       (`install`, `network`, `tool`, `credential`, `docs`, `other`),
       an empty list when it wrote none. A run that failed because the
       MCP server didn't connect or a docs URL 404'd then shows it, and
       the trend doesn't blame the engine. Data, never the report's
       text;
    8. after the grade, first kills every process of `eval-agent`
       (`pkill -KILL -u eval-agent` through `sh -c`, then checked gone
       with `pgrep -u eval-agent`; if one is left, nothing of the run is
       staged or uploaded, not even a record, and the record job counts
       it `lost`, its reason in the job's log), so
       no descendant that left the agent's process group, and none the
       grade started, can write any more; then moves the grade's
       `eval-result.json` to `<run>/eval-result.json`, if it is a regular
       file (read without following a link: a link or anything else
       leaves the run ungraded), and step 7 writes the record. If the
       grade's processes wrote a root `PROBLEMS.md` or `NOTES.md` (the
       game's code runs in it), the run is withheld as a found key
       withholds it, its reason `a report path written during the
       grade`: the project graded had that file, so it is neither
       uploaded without it nor with it, and the reports step 6 took stay
       as they were. Nothing more is taken out of `game`: every
       file left is the game, whatever its kind or name, so the project uploaded is the one graded and
       counted. Then deletes `agent.jsonl`
       (the transcript) and `<run>/reports/`. The repository is public,
       so anyone signed in can download its artifacts (ADR-0111): the
       transcript and the reports never leave the runner, and keeping
       them anywhere waits on Nick's word, as the transcripts do. What
       is uploaded is the game: its code, data and the template's own
       docs as the agent left them, comments and changed `README.md`
       included, as before 3951; the key search below is what guards
       it. Then `game` (less `target/`), `cargo.log` and
       `eval-run.json` are copied into `$RUNNER_TEMP/staging/<run>`,
       which only root can write, and the key's value is searched for in
       that copy, never in `game`. If a file holds it, or the run was
       withheld above for a report path written during the grade, the
       copy and the run's folder are deleted, and the runner writes a new
       `eval-run.json` of its own in their place: `withheld: true`, the
       reason (`key found`, or `a report path written during the grade`),
       and, for a found key only, the path of the file that held it,
       with every occurrence of the key's value in the path replaced by
       `[key]` (a report path's record has no path); never the value nor
       any other field read from the agent's files. That record is
       searched for the value too, and if it still holds it, the path is
       dropped. That record alone goes into
       `staging/<run>` and is renamed into `upload/<run>` as below, so
       the `eval-run-<task>` artifact carries it to the record job (which
       counts it at `per_run_usd`, as a lost run, and keeps its reason),
       and `eval-project-<task>` gets nothing of the run. Passing, the
       copy is renamed
       whole to `$RUNNER_TEMP/upload/<run>` (one rename on one
       filesystem, so the upload sees the run complete or not at all; a
       copy that fails leaves only the staging folder, which nothing
       uploads). So what is uploaded is the bytes searched, the agent
       can't write or forge anything in `upload/`, an earlier run's
       included, and a run stopped before its search finished has
       nothing there;
  - each agent is one small adapter type: its command line and how its
    stream reads. This ticket writes the first adapter Nick chooses; the Claude Code details above are an example.
- **`cargo xtask eval-record <results.json> --planned <matrix>
  <eval-run.json>...`** (`crates/xtask/src/eval/record.rs`): appends the
  runs to the array (a `withheld` run as such, with its reason and the
  file's path, counted at `per_run_usd`), and a `lost` entry for each
  planned run that has no
  `eval-run.json` (a job that hit its timeout), which the plan counts at
  `per_run_usd`. It keeps a summary per task and ISO week: runs, passes,
  the pass rate (`indicative` when there was one run), and the medians
  of minutes, cargo minutes, tokens, cost and lines added.
- **`.github/workflows/agent-eval.yml`**, named "Agent eval":
  - `on: workflow_dispatch` alone (inputs: task, runs; no schedule,
    Q9). Never `push`,
    `pull_request`, `pull_request_target`, or any event a fork can
    start;
  - `permissions: {}` at the top, and `concurrency: { group: agent-eval,
    cancel-in-progress: false }`, so two runs never plan against the
    same `results.json`;
  - the inputs reach scripts through `env:`, never `${{ }}` inside
    `run:` (zizmor's template-injection audit, which 2011 runs on every
    PR);
  - a `plan` job (`contents: read`, no secrets, and `if: github.ref ==
    'refs/heads/main'`, as the environment allows only `main`) reads
    `results.json` from the `eval-results` branch (`git fetch origin
    eval-results`; an empty array when the branch doesn't exist yet)
    and runs
    `eval-plan`;
  - a `run` job: `needs: plan`, the plan's matrix with `max-parallel: 1`
    (one agent at a time, so runs don't share the workspace's rate
    limit), `environment: agent-eval`, `permissions: contents: read`,
    `timeout-minutes: ${{ matrix.timeout }}`. It runs in `container:
    ubuntu:24.04` as 2513's `templates` job does, with the
    `$GITHUB_WORKSPACE` and `$RUNNER_TEMP` variables, not the contexts,
    as 2513 says. Its steps:
    1. `apt-get update && apt-get install -y --no-install-recommends
       git ca-certificates procps`, so the checkout is a repository, the
       grader's `git` works and `pkill` and `pgrep` exist for steps 6
       and 8 of `eval-run`; then `git config --system --add
       safe.directory "$GITHUB_WORKSPACE"`, as the grade runs as
       `eval-agent` in a checkout root owns (`eval-grade` refuses to
       grade when `git rev-parse HEAD` fails, 3951);
    2. checkout with `persist-credentials: false`;
    3. `bash scripts/setup-linux.sh` (2513);
    4. Node from `actions/setup-node`, pinned by commit SHA, then
       `npm install -g "$PACKAGE@$VERSION"` from the matrix (Claude
       Code example: `@anthropic-ai/claude-code` at the exact version);
    5. `cargo xtask eval-run`, the only step with the selected adapter's key (`CLAUDE_CODE_OAUTH_TOKEN:
       ${{ secrets.CLAUDE_CODE_OAUTH_TOKEN }}` in its `env:`);
    6. with `if: always()`, uploads two artifacts kept 30 days, from
       `$RUNNER_TEMP/upload/` only, never a run's own folder (step 8
       builds it once the key search has finished, so a run stopped
       before that publishes nothing): `eval-run-<task>` (the
       `eval-run.json` files only) and `eval-project-<task>` (each run's
       project without `target/`, and its `cargo.log`; the agent's
       reports were taken out at steps 6 and 8 and deleted at step 8);
  - a `record` job: `needs: [plan, run]`, `if: always() &&
    needs.plan.result == 'success'`, `permissions: contents: write`, no
    environment and no secrets, and no code from a run. It checks out
    `main` (for `xtask`), downloads only the `eval-run-*` artifacts,
    checks out the data branch `eval-results` (an orphan branch made on
    the first run), runs `eval-record` with the plan's matrix, and
    pushes with the job's token passed through `env:` (both checkouts
    keep `persist-credentials: false`). The branch holds data only and
    is never merged.
- **`AGENTS.md`**, *Environment*: "Never run `cargo xtask eval-run` on
  Nick's machine: it spends money, and CI runs it (2525)."
- **`evals/README.md`:** how the runs work, how to start one by hand
  (Actions, "Agent eval", Run workflow), how to read `results.json`, and
  that a single run is indicative.
- **`docs/continuity.md`** (the list of accounts and secrets that 2849
  writes first, or parked 2016). If `docs/continuity.md` exists (2849
  or 2016 is done), add a row each here; if not, whichever of them
  writes it adds them (2849 reads every Actions secret and environment
  with `gh api`). **Either order with 2016:** if it is done, add a row
  each here; if not, 2016 adds them. A row each for the chosen provider's workspace, the `agent-eval` environment
  and its `CLAUDE_CODE_OAUTH_TOKEN` secret: where each is kept (never a
  value), who holds it, how to rotate it, and this ticket.

If the PR grows well past 600 changed lines, not counting fixtures, move
`eval-record`'s weekly summary into the page's ticket (step 1) and say
so in the PR.

**Out (do not do):**
- the tasks, the grader and the references (2524); new tasks (each a
  task file of 2524's kind, in a ticket of its own);
- the results page on the website: if Nick said publish, step 1 writes
  its ticket, blocked by this one and by the website (2801). A chart or
  a card on the home page goes there too;
- additional agent adapters after the first chosen one: a ticket each, if Nick picks them;
- running agents on Nick's machine, or from pushes, pull requests or
  forks;
- grading by a model, or judging fun: the verdicts are 2524's checks;
- a gate on new APIs from these numbers: "every new API is judged
  against it" stays a convention; once a baseline has held for some
  months, a ticket may propose a gate;
- real-time tasks: they wait in 2524's task files (snake for 2739, the
  platformer for 1127);
- hiding the references: the agent may read the public repository like
  anyone, and the eval doesn't pretend otherwise;
- publishing transcripts;
- the MCP server (1133), the skills (1134), the setup script (2513),
  compile times (2009), and the lines a template hands its author
  (2512);
- acting on what the runs show, such as 2808's follow-up on docs agents
  can't find: a ticket each.

- the long-horizon brief (30 items, planted traps, forced compactions)
  and its two arms: 3716 and crew#3717, which run on this ticket's
  run code and budget.

## Implementation steps

1. Ask Nick (`ask-nick`) with the estimate, and record his answers in
   `docs/decisions.md`. With the `write-ticket` skill, write a ticket
   for the results page if he said publish (After MVP, blocked by 2525
   and 2801: `pages.yml` copies `results.json` from `eval-results`
   before `zola build`, and a page reads it), and one for each other
   agent he picked. Give him the setup steps, and wait until he says
   they are done.
2. Write `budget.rs`, `evals/budget.ron` and `plan.rs`, with tests on a
   made-up `results.json`.
3. Write the first chosen agent adapter, with tests on a fixture stream
   written from its documented lifecycle, usage and result events (for Claude Code: `system/init` and `result`).
4. Write `run.rs`. Its tests write `sh` fakes into a temporary folder:
   a project maker that copies a small folder, an agent that edits a
   file, calls the `cargo` wrapper (whose real `cargo` is a fake that
   sleeps) and prints the fixture stream, an agent that ignores SIGINT
   and starts a child that sleeps, and a grader that writes a made-up
   `eval-result.json`. No test builds a game or spends money.
5. Write `record.rs`.
6. Write the workflow, and a test in `crates/xtask/tests/cli.rs` that
   reads it as YAML. Run it once by hand, `runs: 1` on tic-tac-toe, and
   put the result in the PR description.
7. Update `AGENTS.md`, `evals/README.md` and, if `docs/continuity.md`
   exists (2849 or 2016), `docs/continuity.md`, and
   run the gates.

## Acceptance criteria

- [x] Nick's answers are in `docs/decisions.md` and `evals/budget.ron`,
      and the tickets step 1 calls for exist.
- [x] `cargo xtask eval-run` without `GITHUB_ACTIONS` exits with code 2
      and starts nothing (a test runs the binary).
- [x] With the fakes, a run writes an `eval-run.json` with every field
      above; a run past its box is marked `timed_out`, and nothing of
      its process group is left (tests, Linux only).
- [x] `cargo_seconds` counts overlapping cargo calls once (a test on a
      made-up log).
- [x] `eval-plan` leaves out the runs that would pass `monthly_usd`,
      counts a run with no cost and a lost run at `per_run_usd`, and
      refuses a k past 360 minutes (tests on a made-up `results.json`).
- [x] A run whose files hold the key's value keeps only an
      `eval-run.json` the runner writes, that names the file and not the
      value (a file named after the key is named `[key]`), and it reaches the record job through `eval-run-<task>`
      while `eval-project-<task>` has nothing of the run (a test with a
      fake key).
- [x] The agent's first message is the task's prompt, the run line
      (3951) and the spend cap; `eval-run.json` has `problems` (a fake
      agent that writes `PROBLEMS.md` with `network, tool` records both)
      and `stopped_before_result`; no root `PROBLEMS.md` or `NOTES.md`
      is in the project that is uploaded, and every other file the
      grade saw is (tests with the fakes).
- [ ] ~~The upload reads only `$RUNNER_TEMP/upload/`, which `eval-run`
      makes after the agent's process group is gone and the key search
      finished on the runner's own copy, after every process of
      `eval-agent` is gone: a run stopped before its search has none
      there, a descendant that left the agent's process group can't
      change what is uploaded, and the agent can't write into
      `upload/` or `staging/` (tests with the fakes, Linux only, and the
      workflow's upload step reads only that folder).~~ (not done: moved
      to 3987, which checks in the container that `eval-agent`'s writes
      into `upload/` and `staging/` are refused; the rest is done and
      tested, see the notes)
- [x] A test reads the workflow as YAML: its only trigger is
      `workflow_dispatch` (no schedule, Q9); `permissions: {}` is at the
      top; only the `run` job names the `agent-eval` environment, and
      only its `eval-run` step names `secrets.CLAUDE_CODE_OAUTH_TOKEN`; only
      `record` has `contents: write`.
- [ ] ~~One run by hand on tic-tac-toe finished with `mcp_connected` true,
      a `cost_usd` and its tokens, and its result is on the
      `eval-results` branch and in the PR description.~~ (not done: moved
      to 3987, as the workflow runs by hand only from `main`)
- [x] `AGENTS.md` has the line, and `docs/continuity.md` the rows if
      `docs/continuity.md` exists (2849 or 2016).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `budget.ron` parsing, with unknown fields refused; the plan (the
  month's cost, the runs left out, the 360-minute cap); reading Claude
  Code's stream from the fixture; the union of the cargo intervals;
  `eval-record`'s entries, lost runs, pass rates and medians; the key
  search.
- Unit, Linux only: `run.rs` with the fakes in a temporary folder, one
  run that finishes and one past a one-second box; a fake agent that
  writes a root `PROBLEMS.md` and `NOTES.md` (moved out before the
  grade and deleted, its kinds kept) and a `levels/NOTES.md`, a
  `levels/1.txt` and a `levels/1.md` (all three graded and uploaded);
  a fake game whose check writes a root `NOTES.md` during the grade
  (the run withheld with that reason, no project uploaded, the agent's
  report unchanged); one whose
  stream has no `result` event (`stopped_before_result`); a run stopped
  before its key search leaves no upload folder; a copy that fails part
  way leaves nothing in `upload/`; a fake agent that starts a child in a
  new session (`setsid`) which writes the fake key into `game` after
  the agent exits: the child is killed by user before the copy, and the
  key, if written, is found in the copy; a fake agent that tries to
  write into `$RUNNER_TEMP/upload/` or `staging/` is refused by the
  file system, and nothing of it is uploaded; a fake agent that names a
  file after the key (the record's path says `[key]`); a grade result
  that is a link (the run is ungraded); a process of `eval-agent` left
  after the kill (nothing of the run is uploaded).
- Integration (`crates/xtask/tests/cli.rs`): `eval-run` with
  `GITHUB_ACTIONS` removed from the child's environment exits 2; the
  workflow read as YAML.
- The one run by hand.

## Completion notes

Done on 2026-12-14. Nick's answers: the money question was his rule of
2026-11-28 (`D-2026-11-28.41`, the evals run on his subscription); he
picked the numbers on the site (2884), and Claude Code first with Codex
off the critical path (3986) (`docs/decisions.md`, 2026-12-14,
`D-2026-12-14.11` to `.13`).

What was built:

- `evals/budget.ron` and `crates/xtask/src/eval/budget.rs`: $25 a run
  and $400 a month by Claude Code's own estimate, k = 1 for a run by
  hand that names none, Claude Code 2.1.347 with `claude-opus-5-5`,
  `publish: Numbers`. `eval/date.rs` reads the UTC days and ISO weeks.
- `cargo xtask eval-plan` (`plan.rs`), `eval-run` (`run.rs`, its process
  part `run/process.rs`, Linux only), `eval-record` (`record.rs`), and
  the Claude Code adapter (`agent.rs`).
- `.github/workflows/agent-eval.yml`: `plan`, `run` (in `ubuntu:24.04`,
  the `agent-eval` environment, one job at a time), `record` (pushes
  `results.json` and `summary.json` to the orphan branch `eval-results`).
- `AGENTS.md`'s line, `evals/README.md`'s *The agent runs*, and
  `docs/releasing.md`'s *Before a release*, step 4 (with a line in
  2005's sign-off): the eval runs at the release commit, each task three
  times, before the MVP and each minor or major release.
- 28 tests in `eval/agent_run_tests.rs` (9 of them whole runs with `sh`
  fakes, Linux only, run in WSL and CI) and 3 in `tests/cli.rs`.

Deviations:

- **No schedule** (Q9, Nick, 2026-12-14: "manual and as a release
  gate"): the ticket planned a weekly cron kept equal to the budget's
  `schedule`. The workflow runs by hand only, the budget has no
  `schedule`, and `docs/releasing.md` runs it before each release.
- **The credential is a subscription's token, not an API key:**
  `CLAUDE_CODE_OAUTH_TOKEN` from `claude setup-token` (Q3, Q5). The
  agent's environment is cleared of all but what it needs, as an
  `ANTHROPIC_API_KEY` would win over the token. Setup step 1 (an API
  workspace and its spend limit) fell away; the caps are
  `--max-budget-usd` and the plan's month.
- **The agent's `CARGO_HOME` is its own** (Q6): its user can't write
  root's. The toolchain is read from the shared `RUSTUP_HOME`, which the
  workflow makes readable.
- **`shuyi new`'s arguments** are `new <dir> --template <t>` (Q7), run
  from the checkout's built `target/debug/shuyi`, as the grader is from
  `target/debug/xtask`.
- **The artifacts are named per task and agent**
  (`eval-run-<task>-<agent>`, `eval-project-<task>-<agent>`), so two
  agents' jobs of one task don't collide; the project's copy leaves out
  `.git/` as well as `target/`, and every link.
- **The signals use `kill -s <signal> -- -<group>`:** the bare image's
  `sh` is `dash`, whose `kill` reads `-KILL -- -<group>` as a bad
  number. The time-box test caught it, and now asserts it ends within
  seconds.
- **No test refuses the agent's write into `upload/` or `staging/`:**
  the tests run with no second user, so they hold the folders' mode
  (700, root's) and that only a finished search is renamed into
  `upload/`; the refusal itself is checked in the container by 3987.
- **The run by hand** waits for the merge (Q8): `workflow_dispatch` and
  the environment need the workflow on `main`. 3987 does it, with
  Nick's setup (`claude setup-token`, the `agent-eval` environment and
  its secret).
- **`docs/continuity.md` doesn't exist yet:** 2869, which writes it,
  now adds this ticket's line (and 2016's clause says so).
- **The weekly summary stayed in `eval-record`** though the PR passed
  600 lines: it was finished and tested (work-ticket §3, a split keeps
  finished work), and moving it would have saved about 100 lines.
- **The sprint's local runner is 3992:** the sprint of 2026-12-15
  amended this ticket with `eval-run --local` (the vendor's CLI on the
  person's machine, a 720-minute box for 4005) the day it was done. It
  is a ticket of its own, so this PR stays the CI runs it was.
- **No size estimate before the code** (the ticket was on
  `tools/unestimated-tickets.txt`, now off it).

Size: 3,526 counted lines, the planner, the runner, the recorder, the adapter and the workflow are one pipeline that does nothing until all of it lands, and all of it was finished and tested before the size was measured

Notes for Nick:

- Before the first run, the setup of 3987: `claude setup-token` in
  PowerShell, then the `agent-eval` environment (only `main`) with the
  secret `CLAUDE_CODE_OAUTH_TOKEN`. The token lasts a year.
- The runs draw on your Claude plan, and only when started: by hand (k = 1,
  up to 3 agent-hours on today's three ready tasks) or before a release
  (k = 3, up to 9). Turn off your account's extra usage to be sure
  nothing is ever billed.

Book: none, xtask's commands are the repository's tools, not the engine's API.
Skills: none, no schema, template, format or problem code changed.
No break.

Follow-ups: 2884, 3986, 3987, 3992
