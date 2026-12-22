---
id: "4107"
title: "A storage read that fails never lets the next write shrink the save: a model property over settings, key bindings, seen tips and the offered-crash marker, with the four losses it finds fixed"
type: bug
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4107 — A storage read that fails never lets the next write shrink the save

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

When a store's read fails at launch, four engine stores carry on as if
nothing was saved, and the next write replaces the player's save with
that near-empty state. Each was read in the code:

- **Settings.** `Ctx::load_settings` (`crates/ui/src/ctx.rs:1848-1872`)
  turns a read `Err` into `Settings::default()` and then sets
  `stored_settings = settings`. The player's next change (a volume, the
  frame cap, a layout) writes the defaults plus that one change.
- **Key bindings.** `Ctx::load_player_keys` (`crates/ui/src/ctx.rs:1383-1393`)
  uses `PlayerKeys::default()` on `Err`, and the next rebind writes it.
- **Seen tips.** `TipsSeen::load` (`crates/ui/src/tips.rs:25-48`) reads
  with `.ok().flatten()`, so a failed read gives an empty set, and
  `TipsSeen::mark` writes back a set holding only the new id.
- **The offered-crash marker.** `offer_last_crash`
  (`crates/platform/src/crash.rs:283-307`) reads `OFFERED_KEY` with
  `.ok().flatten()`, so a failed read treats every report as newer and
  offers an old crash again.

The rule already exists for one store: `profiles::load`
(`crates/ui/src/profiles.rs:292`) says "`storage` can't be read: one
profile, for this launch only; nothing is written". 2875 (the tutorial
keeps a save it couldn't read) and 3095 (a survived panic isn't offered
as a crash) each fixed one instance of this class; neither left a guard
over every store, so the class came back in the four above.

A store that is readable but corrupt also resets settings and keys. That
is arguably meant (a broken file is replaced), so this ticket covers the
read-`Err` path only.

## Nick input

None.

## Scope

**In:**
- A model property over the four stores and `FaultyStorage`
  (`failing_reads` / `failing_key`) in `crates/ui/src/ctx/tests.rs`.
- A model property for `offer_last_crash` in `crates/platform`'s crash
  tests.
- The fix for each store the properties fail on, following
  `profiles.rs:292`'s rule: a store that couldn't be read is not written
  this launch.
- `fatal` added to the crash report's round-trip generator.
- A source scan listing every `storage.read(` in `shuyi-ui` and
  `shuyi-platform`, so a new store must join the model.
- **Either order with 4316:** if 4316 is done, a game's kept save is one
  more store that never writes after a failed read: list its read in the
  scan and run the model over it; if not, 4316 adds both.

**Out (do not do):**
- The level select's progress (`crates/ui/src/screens/levels.rs`), which
  2878 fixes. The scan below still lists its `storage.read(`. **Either
  order with 2878:** if 2878 is done, the scan's entry says it copies a
  text it can't use; if not, 2878 keeps the entry true.
- Save migrations (2110).
- Resetting a store whose text reads but doesn't parse.
- Any change to the `Storage` trait.

## Implementation steps

1. In `crates/ui/src/ctx/tests.rs`, write a proptest model. Generator:
   which store's launch read fails (settings, player keys, tips, or
   none), the stores' starting texts (non-empty, generated from the
   real types), and a sequence of 1..20 operations drawn from
   `change_settings`, `choose_layout`, `request_frame_cap`,
   `set_pad_bindings` and `TipsSeen::mark`, with all writes succeeding.
2. Property: after the sequence, each store's text in the storage is
   either unchanged from the start, or the start plus only the player's
   edits from the sequence. A store whose read failed is unchanged.
3. Fix `load_settings` and `load_player_keys` to remember that the read
   failed and skip the write for this launch (log once, as profiles
   does). Fix `TipsSeen::load` to keep a "not readable" state in which
   `mark` records the id in memory and writes nothing.
4. In the crash tests (`crates/platform/src/crash/tests.rs`), write a
   model over 0..8 random reports (fatal or not, random `when`) and
   random marker-read failures across 1..5 launches. Property: each
   fatal report is offered at most once, and a launch whose marker read
   fails offers nothing and writes no marker.
5. Fix `offer_last_crash` to return `None` when the marker read is `Err`.
6. Add `fatal` to the existing crash report round-trip generator.
7. Add a source-scan test that lists every `storage.read(` call in
   `crates/ui/src` and `crates/platform/src` (outside tests) and fails
   on one not in the model's list of stores, naming the file and line.
8. Keep these as fixed cases beside the properties: a failed settings
   read then one volume change; a failed keys read then one rebind; a
   failed tips read then one `mark`; a failed marker read with one old
   fatal report.

## Acceptance criteria

- [ ] The ctx model property holds over 256 cases, and fails on today's
      `load_settings`, `load_player_keys` and `TipsSeen::load` (checked
      by running it before the fix).
- [ ] The crash model property holds, and fails on today's
      `offer_last_crash`.
- [ ] A store whose launch read fails is never written that launch, and
      the player's changes still apply in memory.
- [ ] The four fixed cases above pass.
- [ ] Guard (AGENTS.md rule 14): the two model properties plus the
      source scan, which fails when a new `storage.read(` in `shuyi-ui`
      or `shuyi-platform` isn't in the model's store list.
- [ ] The completion notes have a `Behaviour:` line (a store that
      couldn't be read is no longer written that launch).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the ctx store model (generator, property and fixed cases in
  steps 1, 2 and 8); the crash marker model (step 4); the round trip
  with `fatal`.
- Unit: the source scan (step 7).

## Completion notes

*(Filled in by the session that completes the ticket.)*
