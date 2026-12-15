---
id: "3799"
title: "A new game's engine-changes workflow writes its issue only from the default branch"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["3796"]
nick_input: none
completed: 2026-12-14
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

- [x] A manual run from a branch other than the default changes no issue on any path (the pin current, past the feed, something new with an open issue or none): its answer is in the run's log.
- [x] A run on the default branch edits, creates and closes the issue as today.
- [x] CI's `templates` job fails a keep step that reaches any `gh issue` write on a branch other than the default, on each path.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: CI's `templates` job runs the keep step over a stand-in `gh`, one case per path, on a branch other than the default.

## Completion notes

- `engine-changes.yml`'s keep step now opens with the check: on a ref
  that isn't the default branch it prints its answer (the past-the-feed
  error, "the engine pin is current", or the body) and exits before any
  `gh` call, so no path (current, past the feed, edit, create, nor the
  label's `gh label create`) writes. 3796's ref check inside the
  past-the-feed close went. The workflow's opening comment says so.
- CI's `templates` job, step *engine-changes publishes a report and
  stops on an error*: the keep step (read out with `yq`) runs over a
  stand-in `gh` that logs its calls, for each path (current, past the
  feed, something new with an open issue, with none), on `main` and on
  `other`. On the default branch each path must make its write (close,
  close, edit, create), so the stand-in is proved to be called; on the
  other branch the log may hold no `issue edit|create|close` nor
  `label create`, and the run's log holds the answer. Run locally over
  `main`'s workflow it fails (`on another branch, the current path wrote
  the engine-changes issue`); over this branch's it passes. The grep for
  3796's `[ "$REF" = "$DEFAULT_REF" ]` went with the check it named.
- `crates/cli/src/template/plans.golden` re-blessed.
- Book: `site/content/learn/book/tools-for-agents.md` says only a run
  on the default branch writes the issue.
- Skills: `skills/shuyi-new-game/SKILL.md` says the same.
- Guides: none, no direction, module or move added.
- Deviation: `tools/context-budget.ron`'s cap for a new `grid` game's
  AGENTS.md comes down from 17,800 to 8,300. 3792 (#949) trimmed the
  template's AGENTS.md to 7,893 bytes after 3513 set the cap, and
  `check-context` fails a cap more than 5 % above its file on a PR that
  changes the template.
- Deviation: the book's paragraph was tightened so it grows by 23 bytes,
  not about 140. `main`'s `llms-full.txt` is already over its 400,000-byte
  budget (400,396 bytes), so CI's `site` job fails on `main` and here
  alike. No ticket: this PR doesn't widen to trim Learn; it was offered
  to Nick as a task of its own.
- Deviation: the stand-in also runs each path on the default branch, a
  positive control the ticket didn't list (a stand-in never called would
  otherwise pass).

Behaviour: shuyi-cli: a new game's `engine-changes.yml` started by hand on a branch other than the default no longer edits, creates or closes the `engine-changes` issue (nor creates its label); it prints its answer in the run's log.

Guard: CI's `templates` job runs the keep step over a stand-in `gh` on every path, on a branch other than the default, and fails on any `gh issue edit|create|close` or `gh label create`

Coordinated: 3980 (#970 also moves `plans.golden`; whichever lands second merges `main` and re-blesses with `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`, never by hand; its `ci.yml` change is in the `tickets` job, not `templates`)
Coordinated: 3949 (#955 sets this ticket's `model:` line; whichever lands second keeps the move to done/ and #955's line at its merge of main)
Coordinated: 3974 (it adds a sentence to `tools-for-agents.md`, which this PR changes too; whichever lands second keeps both at its merge of main)
Coordinated: 3975 (#974 also moves `plans.golden`; whichever lands second merges `main`, re-blesses with `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`, never by hand, then runs `cargo xtask sound-parity give-up`, since `tools/sound-parity/footprint.ron` quotes golden lines; this PR's `engine-changes.yml` hash is not among them)
Coordinated: 4002 (#987 also moves `plans.golden`; same rule as with 3975: whichever lands later merges `main`, re-blesses, then runs `cargo xtask sound-parity give-up`)

Follow-ups: none
