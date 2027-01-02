---
id: "3880"
title: "A keymap gives a Playdate's buttons one way, in `targets`: the file's top-level `playdate` table and `KeymapDef::playdate` go"
type: infra
milestone: "Engine: Playdate"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["registry:pack-version", "snapshot:pack"]
---

# 3880 — A keymap gives a Playdate's buttons one way

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

Found by the audit of 2026-12-22. A keymap file may give a Playdate's
buttons as a top-level `playdate: {…}` table or as `targets: { "playdate":
{…} }`. [ADR-0025](../../docs/adr/0025-controls-fit-screens-declare-actions-targets-have-button-tables-and-the-harness-holds-back-the-rest.md)
decision 1 made the second the way for every target, and kept the first
"for the game's code that reads it". What it costs today, in
`crates/assets/src/keymap.rs`:

- `KeymapDef` has both `playdate` (line 842) and `targets` (849).
  `from_source` fills each from the other (1084-1104): a file with a
  target table has it cloned into `playdate`, a file with neither has all
  of `pad` cloned there. There is an error for a file that gives both.
- `KeymapDef` derives `Serialize`, so a baked keymap stores the table, or
  a second copy of `pad`, once more in every pack.
- `for_playdate()` (999) gives the same `pad` as `for_target("playdate")`
  for every file `from_source` accepts.

In this repository only `keymap/tests.rs` reads the field or calls
`for_playdate`. The input runtime uses `target_buttons`
(`crates/ui/src/input/fit.rs`), and the three example keymaps with a
Playdate table write it under `targets`.

Two ways to write one thing also reach the agents who write keymaps: both
are accepted, and only one is documented in the `shuyi-input` skill. After
0.1.0, taking one away breaks published games' files.

**The game.** ADR-0025 says its code read the field on 2026-10-20. Whether
its `keymap.ron` and code still do is for step 1.

## Nick input

None.

## Scope

**In:**
- Remove `KeymapDef::playdate`, `KeymapDef::for_playdate`, the `PLAYDATE`
  constant and the given-twice error.
- **An old file is refused with the fix in the message.** `RawKeymap`
  keeps a field `playdate`, only to see whether it is there
  (`Option<serde::de::IgnoredAny>`, `#[serde(default)]`). When it is, even
  empty, the error stands at its line and says: the `playdate` table is
  written `targets: { "playdate": { … } }`. Without the field, serde would
  answer only `unknown field`.
- The pack format's version (`pack::VERSION`, `crates/assets/src/pack.rs`)
  rises by one over `main`'s, since a baked keymap loses a field, with a
  clause for it in the constant's doc, and the pack snapshot and golden
  rows that move are accepted again.
- **Either order with 3862** (a keymap's problems placed from the parsed
  tree): if 3862 is done, the refusal's line comes from its `Spans`, and
  the given-twice error's code goes with the error; if not, nothing to do
  (3862 places it).
- ADR-0025 decision 1: the sentence that keeps the field gives way to one
  that says it is gone, and why.
- The game's ticket, written in its repository (`game#NNNN`, linked both
  ways), if step 1 finds a use.

**Out (do not do):**
- Reading the old table and warning: two ways would stay.
- The `targets` table, `for_target`, `target_buttons`: unchanged.
- The buttons any example or template binds.

## Implementation steps

1. Search the game: `gh search code --repo ibasho-corp/visions-of-shuyi`
   for `for_playdate`, `.playdate`, and `playdate:` in its `keymap.ron`.
   Name the pin and what was found in the notes.
2. `keymap.rs`: remove the items above, and in `from_source` use
   `validate_targets` alone. Rewrite its doc (1043-1057), which lists the
   `playdate` section and "a Playdate table given both ways".
3. `keymap/tests.rs`: `playdate_table` (line 1060) goes. Its seven tests
   use `targets_table(&["playdate"], …)` and read `targets["playdate"]`
   (chords, the crank, the system menu, and the errors, whose label
   becomes `targets."playdate": `). Drop the asserts that only compared
   the two ways. `a_file_without_a_playdate_table_uses_pad_on_a_playdate`
   checks `for_target("playdate").pad == pad`.
4. Add the test of the old table's error.
5. The pack version, then the snapshot and the golden rows it moves.
6. The ADR, the game's ticket, and the `Breaking:` lines.

## Acceptance criteria

- [ ] `rg "for_playdate|KeymapDef::playdate|\.playdate\b"` over `crates`,
      `examples`, `templates`, `site` and `skills` finds nothing.
- [ ] A file with a top-level `playdate` table, filled or empty, is one
      error, at the table's line, that names `targets` and `"playdate"`.
- [ ] A file whose Playdate table is under `targets` gives the same
      `for_target("playdate")` as before, and one with none gives `pad`.
- [ ] Each chord, crank, system-menu and missing-action case that the old
      table's tests held is still tested, on `targets`.
- [ ] A baked keymap reads back equal, and `pack::VERSION` is `main`'s
      plus one.
- [ ] The notes have two `Breaking:` lines: one for the file, whose
      `migration` block has `find: ["playdate: {"]` and an `after` of
      `targets: { "playdate": { … } }`, and one for `KeymapDef`
      (`for_playdate()` is `for_target("playdate")`).
- [ ] ADR-0025 says the field is gone.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the old table's error, filled and empty; the moved table tests;
  `for_target("playdate")` with and without a table.
- Snapshot / integration: the pack's snapshot and golden rows;
  `cargo shuyi check --target playdate` on Hello, Grid as before.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
