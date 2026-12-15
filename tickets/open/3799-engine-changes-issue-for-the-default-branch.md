---
id: "3799"
title: "A new game's engine-changes workflow writes its issue only from the default branch"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3796"]
nick_input: none
completed:
---

# 3799 — A new game's engine-changes workflow writes its issue only from the default branch

## Context

A new game's `templates/shuyi-default/base/.github/workflows/engine-changes.yml`
(3722, ADR-0171 §6) keeps one open issue labelled `engine-changes`
holding what changed in the engine since the game's pin. It runs on a
schedule, which GitHub runs on the default branch, and on
`workflow_dispatch`, which anyone with write access can start from any
branch.

The *Keep the engine-changes issue* step writes the issue from whichever
ref the run checked out: it edits the body, creates the issue, or
closes it once the pin is current. A run started by hand from a branch
with another pin therefore overwrites the default branch's plan, or
closes it, with an answer about that branch's pin. The next scheduled
run writes the default branch's plan again, but a closed issue's
discussion stays closed. 3796 guarded only its own new close (on
`SH3022`, the pin past the feed's end) with the ref; CodeRabbit's review
of #951 found the same gap in the step's other writes.

## Nick input

`None.`

## Scope

**In:**
- The keep step changes the issue (edit, create or close) only in a run
  on the default branch (`github.ref` is `refs/heads/` and the
  repository's default branch, as 3796's `SH3022` close checks). A run on
  another branch prints its answer in the log and leaves the issue as it
  was.
- The workflow's opening comment says so.
- CI's `templates` job runs the keep step over a stand-in `gh` on a
  branch that isn't the default, once per path (the pin current, past the
  feed, something new with an open issue and with none), and fails if
  any `gh issue` write (`edit`, `create`, `close`) is called.

**Out (do not do):**
- An issue per branch.
- `shuyi changes` itself (`crates/cli/src/contract/changes.rs`).

## Implementation steps

1. `engine-changes.yml`: at the top of the keep step, before every path
   (current, past the feed, edit, create), exit when `REF` isn't
   `DEFAULT_REF`, after printing the answer. 3796's check inside the
   past-the-feed path then goes.
2. `.github/workflows/ci.yml`, the step *engine-changes publishes a
   report and stops on an error*: run the keep step (read out with `yq`)
   over a stand-in `gh` that logs its calls, with `REF` not the default,
   for each path above; the log holds no `issue edit`, `issue create`
   or `issue close`.
3. Re-bless `crates/cli/src/template/plans.golden`.

## Acceptance criteria

- [ ] A manual run from a branch other than the default changes no issue on any path (the pin current, past the feed, something new with an open issue or none): its answer is in the run's log.
- [ ] A run on the default branch edits, creates and closes the issue as today.
- [ ] CI's `templates` job fails a keep step that reaches any `gh issue` write on a branch other than the default, on each path.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: CI's `templates` job runs the keep step over a stand-in `gh`, one case per path, on a branch other than the default.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
