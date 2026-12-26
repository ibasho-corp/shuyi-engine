---
id: "4254"
title: "A template edit changes the plans' golden only when the list of files or a composed text changes"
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

# 4254 — A template edit changes the plans' golden only when the files change

## Context

`the_engine_templates_plans_are_golden`
(`crates/cli/src/template/tests.rs:1508`) composes the engine's template
three ways (`blank`, `grid`, `blank+private`) and compares an FNV-1a hash
and a path per file with `crates/cli/src/template/plans.golden`. So every
edit under `templates/shuyi-default/`, one word of a README included, must
refresh the file with `SHUYI_BLESS=1`, and the diff is a hash that tells a
reader nothing.

Counted on 2026-12-21 with `git log -p --since=2026-10-25` on the file: 94
commits changed it, and in 80 of them only hashes moved, no path. `cargo
xtask conflict-report` counts it among the files that conflict most: 25 of
the 66 concurrent pairs of PRs that both touched it conflicted there.

What the hashes do prove is worth keeping in a form people can read: which
files each plan writes, and that the composer fills in names, joins stages
and adds the private files as meant. The template's own words are checked
by the games CI makes from it (the `templates` job).

## Nick input

None.

## Scope

**In:**
- `plans.golden` lists each plan's parts and its files' paths, with no
  hash.
- What the composer does to a text is pinned as text, in snapshots of two
  or three small composed files: one with a name filled in
  (`crates/game/Cargo.toml` or `shuyi.ron`), one joined from stages (the
  `stages.rs` of `grid`), and one the private-files answer changes. Pick
  short files that seldom change.
- The check that composing one plan twice gives the same bytes stays.
- `fnv` goes from the test if nothing else there uses it.
- The open tickets that tell a worker to refresh the hashes lose that
  step, or keep it only for the files they add: 2578, 2773, 2848, 3242,
  3294, 3486, 3492 and 3762 (`git grep -n plans.golden -- tickets/open`;
  3242 says it without the file's name).

**Out (do not do):**
- Any change to the template or the composer.
- The other goldens.

**Estimated size:** about 120 lines (tests 60, golden and snapshots 40,
tickets 20).

## Implementation steps

1. Change the golden's text in the test, and write the file again.
2. Add the snapshots of the composed files.
3. Edit the eight open tickets, and the test's own message.

## Acceptance criteria

- [ ] Changing a word in `templates/shuyi-default/base/README.md`, or a
  step in its CI workflow, fails no golden or snapshot of
  `template/tests.rs` (tried by hand, and said in the notes).
- [ ] Adding, removing or renaming a template file still fails
  `the_engine_templates_plans_are_golden`, naming the path.
- [ ] A composer that leaves a placeholder unfilled, or drops a stage,
  fails a test that shows the text.
- [ ] No open ticket asks for the hashes to be refreshed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Snapshot: the plans' paths, and the composed files above.
- Unit: composing twice gives the same bytes, as today.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
