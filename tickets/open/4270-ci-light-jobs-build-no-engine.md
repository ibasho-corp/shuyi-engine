---
id: "4270"
title: "CI jobs that need no engine stop building or formatting it, and check-workflows holds them to it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4270 — CI jobs that need no engine stop building it

## Context

From the audit of 2026-12-22: six auditors found the same waste. 3963
(done, [ADR-0236](../../docs/adr/0236-xtask-light-build-xtask-process.md))
made `cargo xtask-process`, a build of xtask with none of the engine's
crates. `crates/xtask/src/usage.txt` marks the commands that need the
engine (`| engine`). Only the `tickets` job, `pr-body.yml`, the
adr-index bot and the hooks use the light build. Other jobs still build
`shuyi-cli`, the engine and `shuyi-sound` to run commands with no mark:

| Job | Its unmarked commands |
| --- | --- |
| `site` (`ci.yml:2463`, `2488`, `2497`) | `site-data`, `check-book`, `llms` |
| `crew` (`ci.yml:2571`) | `crew`, and then the light build too, through `shuyi-crew.ron` |
| `no-std` (`ci.yml:1707`) | `check-no-std`, which reads source files |
| `modules` (`ci.yml:1962`) | `check-modules`, which reads two docs and `cargo metadata` |
| `ci-result` on a re-run (`ci.yml:2672`), `flaky-rerun.yml`, `flaky-sightings.yml`, `calibrate.yml` | `flaky …` |
| `web-tutorial` (`ci.yml:806`), `api` (`2056`, `2062`), `tutorial-tries` (`1000`), `exercises` (`1021`), `pages.yml`, `release.yml` | see step 4; the first, third and fourth are 4295's and 4293's |

**Measured**, in seconds, in four CI runs (51173559694, 51185651728,
51199492650, 51211440969): `check-no-std` 56, 51, 91 and 59;
`check-modules` 66, 49, 108 and 62; `site`'s three steps together 186, 147,
225 and 142. The light build with the whole ticket lint took 72, 74, 57 and
22 in the `tickets` job.

**The gain is small and is runner time only.** Most of either build is
xtask itself: cold on Nick's machine, 135 s full against 105 s light
(ADR-0236). The audit estimates 3 to 6 of about 400 runner minutes a run,
and one engine cache fewer. No pull request's longest chain gets shorter.
`site` and `crew` run on every push, docs-only ones too.

**`check-book` probably builds twice.** `site-data` writes pages under
`site/content/learn/`, a folder `crates/cli/build.rs:64` embeds and
watches, so the next full `cargo xtask` compiles `shuyi-cli` again. This is
inferred: `check-book` takes 36 to 42 s in CI and under a second here. The
light build has no `shuyi-cli`, so the cause goes with it.

**The same waste in `cargo fmt`.** `cargo fmt --all` formats a workspace's
members and its path dependencies. A game CI checks depends on the engine
by path, so each check formats the engine again, which `lint` has done. In
the log of `tutorial (1/2)` that took 5.2 to 5.8 s in each of eight steps.

## Nick input

None.

## Scope

**In:**
- **`site` and `crew`** call `cargo xtask-process`. `site` builds nothing
  else with cargo, so it takes the `tickets` job's cache settings
  (`shared-key: tickets`, `workspaces: ". -> target/process"`). `crew`
  keeps its own key and caches both `target`, where `cargo build -p
  shuyi-crew` writes, and `target/process`.
- **`check-no-std` and `check-modules`** become steps of `checks`, which
  builds the full xtask already, has the same `needs` and `if`, and may
  host them: `COMMANDS` in `workflows/reuse.rs` classes both
  `Reads::Code`. Their steps in `gates.rs` move to a gate of `checks`.
- **The `flaky` commands** in the four places above, and in
  `scripts/flaky-failures.sh` and `scripts/flaky-sightings.sh`.
- **`api`, `pages.yml` and `release.yml` only where a run is faster**
  (step 4).
- **Either order with 4293** (`tutorial-tries` and `exercises` call the
  light build) **and 4295** (`web-tutorial` does): a job whose ticket isn't
  done has a row in the guard's table until it is, and that ticket takes
  its row out; if both are done, they need none.
- **The guard**, a rule of `check-workflows` for the repository's own
  workflows: a job that runs `cargo xtask <command>` where no command of
  the job is marked `| engine` fails and is told `cargo xtask-process`. A
  table in the module allows a job, with why. It reads
  `reuse::xtask_commands` and `usage::needs_engine`.
- **`cargo fmt --check`** in place of `cargo fmt --all --check` for the
  games and copies CI makes: `ci.yml:965` (`tutorial`), `1370` (the long
  name), `1511` (`perspectives`), `2006` (the outside module) and
  `crates/xtask/src/exercises.rs:177`. The same rule file fails `cargo fmt
  --all` in any job but `lint` and `templates`.
- ADR-0236 §5 and §6 say who runs the light build: amend them. §5 also
  says `checks` runs `sound-parity budget`, which 4239 moved to
  `xtask-tests`.

**Out (do not do):**
- The `templates` job's `cargo fmt --all --check`, `gates.rs`' demo games
  and the shipped gate list: 2033 holds them equal.
- Running one gate by its name: 4284, which leaves `ci.yml` alone.
- When the `crew` job runs: 3961.
- Sharing or cutting any other cache: 3965.
- Which jobs run for which diff: 4201.
- `conflict-report.yml`: 4253 deletes it. Until then it has a row in the
  guard's table.
- Making xtask itself compile faster.

**Estimated size:** about 350 lines (workflows 80, code 110, tests 110, docs 50).

## Implementation steps

1. Write down the baseline: the minutes of `site`, `crew`, `no-std`,
   `modules` and `checks`, and of the steps above, in the last three
   warm runs of `main` (`gh run view <id> --json jobs`). Read `site`'s log
   for whether `check-book` compiles `shuyi-cli`.
2. `site`, `crew` and the `flaky` calls. The `save-if:` stays exactly
   `SAVE_IF`, or `check-workflows`' rule 1 fails.
3. Move the two checks into `checks`, with `if: ${{ !cancelled() }}` as its
   neighbours have. `modules`' and `no-std`'s later steps may compile what
   xtask's build used to leave them: compare whole jobs, not steps.
4. Try `cargo xtask-process` in `api`, `pages.yml` and `release.yml` on the
   PR. These build other
   things in `target/`, so their caches list both folders. Keep it where
   the job is faster by 20 s or more. Give each other one a row in the
   guard's table with its numbers.
5. Check on a game of two members that `cargo fmt --check`, run from the
   workspace's root, reports a badly formatted file of each member. Then
   change the five places.
6. The guard with its fixtures, `workflows.rs`' header, the amended ADR,
   the `run-gates` table, and `tools/ci-jobs.ron`'s seconds for the jobs
   that changed.

## Acceptance criteria

- [ ] `site`'s and `crew`'s logs on the PR compile no crate of the engine for xtask.
- [ ] `no-std` and `modules` run no `cargo xtask` command, and `checks` runs both checks.
- [ ] **Guard:** `check-workflows` fails a fixture job whose only commands are unmarked and called through `cargo xtask`. It passes one with a marked command, one through `cargo xtask-process`, and one in the table.
- [ ] **Guard:** it fails `cargo fmt --all` in a fixture job other than `lint` and `templates`.
- [ ] The notes give the minutes of each changed job before and after, from warm runs, and the sum.
- [ ] A change that made its job slower is undone and has a row in the table.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the two guards' fixtures, and the rule over the repository's own
  workflows.
- Unit: `gates.rs`' tests of the gates that moved.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
