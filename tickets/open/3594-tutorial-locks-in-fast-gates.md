---
id: "3594"
title: The tutorial locks gate runs in `gates --fast`
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3594 — The tutorial locks gate runs in `gates --fast`

## Context

Each tutorial step under `site/tutorial/NN-*/` is a game with its own
`Cargo.lock`, which locks the engine's crates by path, `shuyi-cli`
included; `site/tutorial-steps/locks/` keeps the copies the steps are
made from. CI's `tutorial`, `exercises` and `tickets` jobs read them
`--locked`. A new dependency of an engine crate makes every one of them
stale, and those three jobs fail.

2073 added the gate that finds this in seconds: `tutorial locks` in
`crates/xtask/src/gates.rs` runs `cargo metadata --locked` in each step,
and only when `touches_tutorial_locks` matches the diff: a manifest or
lock of the engine's crates or the root, or a file under `site/tutorial/`
or `site/tutorial-steps/`.
But it isn't one of `--fast`'s gates (no `.fast(…)`), and the local run
is `--fast` alone (ADR-0166, the `run-gates` skill): it never runs before
a push. So the same failure reached CI three times in a fortnight:

- 3804 (#767), new font crates in `shuyi-assets`;
- 2118 (#761), `shuyi-procgen`;
- 3434 (#788), `sha2` in `shuyi-cli`: `tutorial (1/2)`, `exercises`
  and `tickets` failed with "cannot update the lock file … because
  --locked was passed", fixed by a second push that refreshed the locks.

The fix that held before (2073's gate) lives in a run nobody makes
locally. This ticket puts it in the run everyone makes.

## Nick input

None.

## Scope

**In:**
- `tutorial locks` gets `.fast(Fast::Yes)`, keeping its `Local::When`
  rule, so `--fast` runs it only when `touches_tutorial_locks` matches
  (a manifest or lock that can make a step's lock stale, or a file under
  `site/tutorial/` or `site/tutorial-steps/`), and says "not needed"
  otherwise.
- Its failure prints the existing hint (the refresh loop and
  `cargo xtask tutorial-steps --locks`).
- `--fast`'s list in the `run-gates` skill (its *Before a push* and the
  gates' table) and `AGENTS.md`'s hooks paragraph name it, as they name
  the `tutorial steps` gate.

**Out (do not do):**
- Refreshing the locks by itself (a gate reports; the hint says how).
- `fuzz/Cargo.lock` and `tools/export-check/lune-cafe/Cargo.lock`: no
  CI job reads them `--locked` against the engine's crates today.
- Changing CI's jobs.

## Implementation steps

1. In `crates/xtask/src/gates.rs`, add `.fast(Fast::Yes)` to the
   `tutorial locks` gate.
2. Update the tests in `crates/xtask/src/gates.rs` that list `--fast`'s
   gates or their plans, and add one: with a changed
   `crates/cli/Cargo.toml`, or a file under `site/tutorial/`, the gate
   is planned in `--fast`; with only a `.rs` file under `crates/`
   changed it is "not needed".
3. Update the `run-gates` skill and `AGENTS.md` (the pre-push hook's
   list of gates) to name it.

## Acceptance criteria

- [ ] `cargo xtask gates --fast` on a diff that changes
      `crates/cli/Cargo.toml` runs `tutorial locks`, and fails when a
      step's lock is stale, printing the refresh hint.
- [ ] On a diff `touches_tutorial_locks` doesn't match (a `.rs` file
      under `crates/` alone), its row says "not needed"; one that changes
      a file under `site/tutorial/` runs it.
- [ ] A test in `crates/xtask` holds both.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the gate's plan under `--fast` for a manifest change and for a
  `.rs`-only change.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
