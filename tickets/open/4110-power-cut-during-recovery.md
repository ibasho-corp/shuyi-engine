---
id: "4110"
title: "The power-cut suite cuts inside recover() and inside the sweep after a restart, and runs every pair of operations on two keys"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4110 — The power-cut suite cuts inside recovery and the sweep, and runs every pair

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3045 made saves survive a power cut and wrote the power-cut suite
(`power_cut_suite`, `crates/ui/src/storage/power_cut.rs:147`), with
eight promises that three backends run: the fake disk
(`crates/app/src/storage/native/fake_disk.rs:202` and `207`), the
Playdate (`crates/playdate/src/storage.rs:246` and `251`) and key files
(`crates/ui/src/storage/key_files.rs:432`).

The suite cuts the power only once per case. Read in the code:

- Promise 8 cuts `apply`, restarts and calls `recover()` with the power
  on (`power_cut.rs:245-250`). `set_back_import` (line 286) recovers
  with the power on too. A flicker during recovery is never tried.
- `KeyFiles::write` runs `sweep()` first (`key_files.rs:172`, `sweep`
  at line 115), and no case cuts inside that sweep after a restart that
  left a `.tmp` file.
- Each case runs one operation; no case runs two in a row against the
  same keys.

3276 (save slots) builds on this storage, so a double fault there loses
a slot.

## Nick input

None.

## Scope

**In:**
- Promise 9: a cut inside `recover()`.
- Promise 10: a cut inside the first write's sweep after a restart.
- `power_cut_sequences`: a bounded-exhaustive run over pairs of
  operations on two keys, against a model.
- 3045's mutants kept as teeth checks for the new promises.
- **Either order with 3276:** if 3276 is done, add a slot write and an
  autosave as operations in `power_cut_sequences`; if not, nothing to do
  (3276 adds them to the sequences when it lands).

**Out (do not do):**
- A new backend.
- Changing what a backend writes, unless a new promise fails on it (then
  the fix is in scope, with a `Behaviour:` line).

## Implementation steps

1. Promise 9 in `power_cut.rs`: after the cut of promise 8 and a
   restart, cut `recover()` after each `n` of its operations, restart,
   run `recover()` again with the power on, and check that every key
   reads all its old values or all its new ones.
2. Promise 10: make a cut that leaves a `.tmp` file, restart, then cut
   the first `write` after each `n` operations of its sweep; after a
   restart, the key reads its old or its new value.
3. `power_cut_sequences`: for every ordered pair of operations from
   {overwrite, first write, delete, write `""`, write `"\0"`} over two
   keys, and every cut point in the pair, check the keys against a model
   of acknowledged values (they read their last acknowledged value) and
   in-flight values (old or new).
4. Run promises 9 and 10 and the sequences from `power_cut_suite`, so
   the three callers run them with no change.
5. Keep 3045's mutants (the `should_panic` cases in `power_cut.rs`'s
   tests) and add one mutant each for promises 9 and 10 that the new
   promise catches.

## Acceptance criteria

- [ ] The three backends pass promises 9 and 10 and the sequences, or
      the backend that fails is fixed with a `Behaviour:` line.
- [ ] Each new promise has a mutant that fails it, named in its
      `should_panic` message.
- [ ] Guard (AGENTS.md rule 14): the new promises, run by every caller
      of `power_cut_suite`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Bounded-exhaustive: `power_cut_sequences` (every pair, every cut).
- Unit: promises 9 and 10 and their mutants.

## Completion notes

*(Filled in by the session that completes the ticket.)*
