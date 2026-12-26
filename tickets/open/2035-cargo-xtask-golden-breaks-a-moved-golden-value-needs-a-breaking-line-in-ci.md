---
id: "2035"
title: "Cargo xtask golden --breaks: a changed or removed golden value fails CI's tickets job without a Breaking: line naming its table"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2116"]
nick_input: none
completed:
---

# 2035 — `cargo xtask golden --breaks`: a moved golden value needs a `Breaking:` line

## Context

2116 added golden tables (`shuyi_assets::golden`): values a build gives
(a record's state hashes, a decoded asset's `state_hash`), pinned in
`**/tests/golden/*.ron` and checked on x64, ARM64 and wasm32 by CI's
`test` and `determinism` jobs. It added `cargo xtask golden --bless`,
which rewrites the tables a run gives (`crates/xtask/src/golden.rs`).

2116 also planned `--breaks`: the CI check that a PR which changes or
removes a golden value names it in a `Breaking:` line. Its **Size** rule
moved it here: 2116's diff was past 450 lines before `--bless` (the
module's docs and tests, the two tables' tests and the xtask).

The rule itself is written. 4248's version policy counts a changed or
removed golden value as a breaking change: in an engine crate's table,
or in an example's table when that example's own `src/`, `files/`,
`tests/records/` or `Cargo.toml` didn't change in the same PR. Today
nothing checks it: a PR can bless a moved value and say nothing, and the
game finds it at its next pin bump. The `api` job (2010, ADR-0038)
checks the same kind of rule for the public API; this ticket reuses its
pieces.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

**Which job.** The fix this check asks for is a line in
`tickets/done/NNNN-….md`, which is a docs-only push, and such a push
reuses the last run's code jobs, `determinism` among them
([ADR-0226](../../docs/adr/0226-a-docs-push-reuses-the-last-runs-code-jobs.md)).
In `determinism` the check would stay red after the line was added, the
trap ADR-0226 §1 names for `api`. So it runs in the `tickets` job, which
runs on every push, has the whole history and already checks done
tickets against `HEAD^1`. The check is a git diff and text, so it needs
no wasm build.

Amended 2026-12-22 (audit): the step moves from `determinism` to
`tickets`, and reads the PR's title before its branch.

## Nick input

None.

## Scope

**In:**

- **`cargo xtask golden --breaks --base <rev> [--pr-branch <branch>]
  [--pr-title <title>]`** in `crates/xtask/src/golden.rs`, beside `--bless`, with its lines in
  `main.rs`'s `match` and `usage.txt`'s `golden` entry:
  - reads `git diff -U0 --no-renames <base> -- ':(glob)**/tests/golden/*.ron'`
    through 2010's `Runner` (`crates/xtask/src/api.rs`), which the tests
    fake. A removed row line (a `-` line holding a `"name": ` entry) is a
    changed or removed value; added rows are not;
  - then:
    1. none: pass;
    2. a table of an example (`examples/<name>/tests/golden/`) whose
       `src/`, `files/`, `tests/records/` or `Cargo.toml` changed in the
       same diff (`git diff --name-only <base>`): its rows moved with its
       own rules, not with the engine. Pass, and say so;
    3. otherwise, when the PR is a ticket's work (`Pr::kind` gives
       `PrKind::Work`, `crates/xtask/src/tickets/pr.rs`: the title
       first, then the branch), that ticket's file in `tickets/done/`
       must have, under `## Completion notes`, a
       `Breaking:` line (`breaking_lines`, `tickets.rs`) that contains each
       changed table's file name. If not, it fails, printing the rows and
       an example line: `Breaking: shuyi-assets: formats.ron "lights:
       lights": <what a game sees>`;
    4. any other kind of PR (Sonar's, a bot's, a ticket-only one): fail.
       A PR without a ticket's work doesn't move a golden value; the
       message says to write one.

    Without `--pr-branch` (a local run) it prints what it found and
    passes. Reuse `api.rs`'s `done_ticket` (make it `pub(crate)`)
    rather than a copy.
- **The CI step**, in the `tickets` job of `.github/workflows/ci.yml`,
  beside *Check the docs' rules* and written as that step is: on a pull
  request only, the title read by `scripts/pr-title.sh` (with its
  `--notice`), then the light build, `cargo xtask-process golden
  --breaks --base HEAD^1 --pr-branch "$HEAD_REF" --pr-title "$title"`.
  The job has the history and the `env:` already. The step's comment
  says why it isn't in `determinism` (Context).
- **Docs:** the module docs of `shuyi_assets::golden`
  (`crates/assets/src/golden.rs`, *A moved value is a break*) and
  `.claude/skills/run-gates/reference/determinism.md` say CI's `tickets`
  job now checks the `Breaking:` line; `usage.txt`'s entry for
  `golden`.
- **Either order with 4285:** if 4285 is done, `--breaks` and `-p` are
  refused together, and `--breaks` goes beside `--bless [-p <crate>]…` in
  `usage.txt`; if not, nothing to do (4285 refuses them together).

**Out (do not do):**

- The golden tables, `--bless` and the `determinism` job (2116, done).
- The rule's wording in the version policy (4248 holds it).
- The public API's `Breaking:` rule and the `api` job (2010).

## Implementation steps

1. Read `crates/xtask/src/golden.rs` (`--bless`, its `Runner` use and
   tests), `crates/xtask/src/api.rs` (`rule`, `done_ticket`,
   `changed_files`), `tickets.rs`'s `breaking_lines`, and `Pr` and
   `PrKind` in `tickets/pr.rs`.
2. Write the diff reader (rows changed per table) and the rule as pure
   functions over the diff's text, the changed files and a
   `done_ticket` closure, as `api::rule` takes one; then `breaks(root,
   options, runner)` that runs `git` and calls them.
3. Wire `--breaks` into `main.rs`, with its options parsed as
   `api::Options::parse` parses its own.
4. Add the CI step to `tickets`.
5. Prove it on a demo PR, closed unmerged, from a branch
   `t2035-breaks-demo` cut from this ticket's branch once this ticket is
   in `done/` there (`work-ticket` §5), so the ticket lint passes on it.
   Its base is this ticket's branch, not `main`. On it:
   - change the input of one row in
     `crates/assets/src/format/golden_tests.rs` and bless: `--breaks`
     fails, asking for a `Breaking:` line;
   - add the line to this ticket's completion notes on that branch, in
     a push of its own that changes nothing else: `--breaks` passes.
   Link both runs from this PR's body.
6. Update the docs (Scope), run the gates.

## Acceptance criteria

- [ ] `cargo xtask golden --breaks` fails on a PR that changes or
      removes a golden value without a `Breaking:` line naming its
      table, and passes with one, or when only rows were added (unit
      tests and the demo PR).
- [ ] An example's table whose example's own files changed in the same
      diff passes without a line (unit test).
- [ ] A PR that is no ticket's work fails on a moved value, and one
      whose title names the ticket on a `claude/…` branch reads that
      ticket (unit tests).
- [ ] CI's `tickets` job runs it on every pull request, and on the demo
      PR a push that adds only the `Breaking:` line turns `tickets`
      green.
- [ ] The demo PR's two runs are linked from this PR.
- [ ] The book needs no change (the completion notes have a `Book:` line
      if the public API changed; it shouldn't: this is the xtask).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `crates/xtask/src/golden.rs`, on fake diffs: only added rows; a
  changed row with and without the line; a removed row; an example whose
  own `src/` changed; a ticket named by the title alone; a PR with no
  ticket; no `--pr-branch` (prints and passes).
- CI: the step itself, shown by the demo PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
