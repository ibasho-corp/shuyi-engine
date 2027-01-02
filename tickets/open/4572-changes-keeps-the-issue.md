---
id: "4572"
title: "`cargo shuyi changes --issue` keeps a game's engine-changes issue, not 100 lines of shell each game copies"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["templates/shuyi-default/base/.github/workflows/engine-changes.yml", ".github/workflows/ci.yml", "crates/cli/src/contract/changes.rs"]
---

# 4572 — `shuyi changes --issue` keeps the engine-changes issue

## Context

From the audit of 2026-12-22.

A new game's `engine-changes.yml` runs once a week and keeps one GitHub
issue with what changed in the engine past the game's pin
([ADR-0171](../../docs/adr/0171-a-game-reads-the-change-feed-with-curl-from-its-pin.md)
§6). The work is in about 108 lines of shell (`:68-175`), which every game
copies:

- it runs `cargo shuyi changes` twice, as JSON and as text, and tells an
  error from an answer by looking for `error[SH` on stderr (`:97`);
- it cuts the body at 60,000 bytes (`:109`);
- it chooses between edit, create, close and leave, over the branch, a pin
  past the feed (`SH3022`) and a current pin.

To test that shell, `ci.yml:1157-1291` (135 lines) downloads `yq`, takes the
`run:` texts out of the YAML, writes a false `cargo` and a false `gh`, runs 4
answers and 4 paths on 2 branches, and searches the YAML for exact strings.
It runs in each of the `templates` job's legs. No `cargo test` reaches it.

A fix never reaches a game that has the file already. The file has been
fixed twice (3796, 3799), and two open tickets plan more of the same shell:
4056 (the engine's commit as an input) and 4084 (where the cut falls).

With the logic in `shuyi-cli`, it is tested like the rest, and a game gets
each later fix when it moves its pin.

## Nick input

None.

## Scope

**In:**
- **`cargo shuyi changes --issue`**, a flag of the command line only, as
  `playtest`'s `--report` is. It is never a field of `ChangesInput`: MCP
  serves `changes` as a tool that only reads (ADR-0171 §1).
- **What to do is a pure function** over the answer, the run's branch, the
  default branch and the open issue: `Edit`, `Create`, `Close` with its
  comment, or `Leave` with its reason; the body; and the exit code. The
  rules are today's:
  - a run off the default branch writes nothing and prints its answer;
  - a current pin closes the issue ("the engine pin is current");
  - `SH3022` closes it with the error quoted, then the run fails;
  - any other error fails and leaves the issue alone;
  - news edits the open issue, or creates one with the label, exit 0.
- **`gh` runs behind a trait.** `repos/host.rs` has one (`Host`, with
  `Ran`), and its fake. Take out the part both need (`run`), so `changes`
  doesn't have to answer for private files.
- **The branch and the repository** come from the environment the workflow
  sets (`GITHUB_REF`, `DEFAULT_REF`, `GH_REPO`, `GH_TOKEN`). Without them
  the flag is refused, with what to set: it is for a workflow.
- **The cut** is in Rust, with its number as a constant.
- **The feed is fetched with patience:** the step keeps today's `curl
  --retry 40` line and gives `--feed`.
- **The workflow** becomes checkout, Rust, the cache, setup, the fetch,
  4056's `engine_sha` step (below) and one
  `cargo shuyi changes --issue --feed …` step.
- **`ci.yml`:** the step, `yq` and its pin go. The step before it (`changes
  over a fixture feed`) and actionlint stay.
- An ADR that amends ADR-0171 §6 and ADR-0219 §5: who keeps the issue.
- **From 4056 (done):** the template's `engine-changes.yml` takes the input
  `engine_sha`. Its check, and the look-up in the feed with its notice, are
  in the step *What changed since the pin*: they stay as they are, in a step
  of their own beside the fetch. `engine_sha` is never passed to `--to`.
  Their cases in `ci.yml`'s step (held, unheld, bad and short) are kept
  when that step goes, without `yq`.
- **From 4084 (done):** the cut is `text_within`, which the workflow calls
  by `--max-bytes` with its `limit=` less its heading. The body's function
  calls it instead, and the guard test
  (`a_games_issue_holds_every_break_or_says_how_many_it_leaves_out`) then
  reads the constant.

**Out (do not do):**
- Writing to a game that has the old file. It keeps working, since no flag
  it uses changes. The `Behaviour:` line says how to take the new one.
- The scripts with which this repository's own workflows keep their issues.
- Moving the pin, or opening a pull request.

**Estimated size:** about 650 lines (code 250, tests 280, docs 120), and
about 230 lines of YAML and shell removed.

## Implementation steps

1. The pure function, with the 8 cases of `ci.yml`'s step as a table test.
2. The trait and the two `gh` reads and writes: `issue list --label
   engine-changes --state open --json number`, then `label create --force`,
   `issue edit`, `create` or `close`. A body goes on stdin (`--body-file
   -`), never in the arguments.
3. The flag in `changes.rs`' argument reader and usage, and in
   `contract/flags.rs`.
4. The template's workflow, `plans.golden`, then `ci.yml`.
5. The ADR, `docs/change-feed.md`, `SH3022.md` and `SH3023.md` where they
   describe the workflow.
6. Run the workflow once in a scratch game on GitHub, by hand, only with
   Nick's yes; else say in the notes that it wasn't.

## Acceptance criteria

- [ ] The table test has each case `ci.yml` tested: a report, an error, a
      pin past the feed and one not placed; and current, past, edit and
      create, each on the default branch and on another.
- [ ] **Guard:** a test over the fake `gh` shows that a run off the default
      branch, and one that failed with any code but `SH3022`, makes no call
      that writes.
- [ ] `ChangesInput` and the schemas are unchanged.
- [ ] `--issue` with no `GITHUB_REF` is refused, exit 2.
- [ ] The template's workflow has no `jq` but in 4056's `engine_sha` step,
      no `grep` and no `gh`, and passes actionlint and zizmor. `ci.yml` names
      no `yq`.
- [ ] A body over the limit is cut at a character's edge and says so.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the table; the body's head and cut; a failed `gh issue list` stops
  before any write.
- Integration: `contract::cli::main` with `--issue` over the fake host.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
