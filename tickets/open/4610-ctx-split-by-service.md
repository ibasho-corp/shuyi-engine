---
id: "4610"
title: "`Ctx`'s services each have a file of their own under `crates/ui/src/ctx/`, with no change to the public API"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/ctx.rs", "crates/ui/src/ctx/**"]
---

# 4610 — `Ctx`'s services each have a file of their own

## Context

Found by the audit of 2026-12-22. `crates/ui/src/ctx.rs` has 2,222 lines.
It holds the `GameData` trait (lines 95-316), a struct of about 50 fields
(439-639), and one `impl<G: GameData> Ctx<G>` from line 654 to 2200. That
`impl` is several services that barely call each other: text and language,
music picks and voices, the keyboard layout and bindings, the log and the
frame's measures, settings and the frame cap, the player's files, profiles.

Why it costs something:

- 31 open tickets name the file, about 6 of them parked (counted with a
  search of `tickets/open`). A session that has to understand one service
  pages through all of them, in three reads.
- Tickets cite its line numbers, and they drift with each change to any
  other service. One open ticket places `load_settings` at 1848-1872; it
  is at 2005 today.
- `tools/conflict-weights.ron` gives the file a conflict rate of 16.6 %,
  over only 6 pairs of PRs: a hint, not a proof.

This is a pure move. A session that changes one service then opens a file
of 110 to 290 lines and, for the fields, `ctx.rs` at about 900 (both
estimated from today's line ranges). A session that needs one function and
already reads by range gains little.

**Either order with 2425:** if 2425 is done, its scan for `self.layout =`
and `self.layout_from =` reads `ctx.rs` alone: make it read every file of
`ctx/` but the tests too. If not, nothing to do (2425 scans both).

**Either order with 3517:** if 3517 is done, `tools/size-budget.ron` lists
`ctx.rs` with a limit of its own: remove the entry, since the file falls
under 1,500 lines. If not, nothing to do.

## Nick input

None.

## Scope

**In:** these moves, each item with its doc comment, word for word:

| File | What moves there (line numbers of today) |
| ---- | ---- |
| `ctx/game_data.rs` | `GameData` (88-316), `named_frame`, `named_look`, `NO_FONTS` (318-340) |
| `ctx/text.rs` | `text` to `help_keys` (1067-1307) |
| `ctx/voices.rs` | `pick_music` to `has_voices` (1309-1433) |
| `ctx/layout.rs` | `layout` to `load_player_keys` (1435-1547), `with_layout` to `shown_layout` (1715-1762), `default_layout` (723-728), `resolve_layout`, `profile_layout` (2131-2153) |
| `ctx/tools.rs` | `log` to `take_warnings` (1549-1713), `load_debug_view`, `set_debug_channel` (2071-2100) |
| `ctx/settings.rs` | `settings` to `next_frame_cap_serial` (1764-1935), `apply_theme`, `write_settings`, `load_settings` (1982-2036) |
| `ctx/files.rs` | `offer_file` to `take_file_requests` (1937-1980) |
| `ctx/profiles.rs` | `profiles` to `load_profile` (2102-2129), `add_profile` to `keep_profiles` (2155-2199) |

- `ctx.rs` keeps the module's doc, the constants, the small enums
  (`IdleMotion`, `Keyboard`, `KeyPrompt`, `SessionState`, `LayoutFrom`),
  `struct Ctx`, `new`, `with_storage`, the fonts, cursor, look, shake,
  flash and module-state functions (730-1065), and the two free functions
  at the end.
- The new modules are private. `ctx.rs` has `pub use
  game_data::{GameData, named_frame, named_look};`, so
  `shuyi_ui::ctx::GameData` and the rest keep their paths.
- A private method called from another of these files becomes
  `pub(super)`: a child module sees its parent's private fields, but
  neither the parent nor a sibling sees a child's private methods. Known
  ones: `default_layout`, `resolve_layout`, `load_player_keys`,
  `write_settings`, `load_settings`, `pick_lang`, `load_debug_view`,
  `load_profile`. The compiler names any other. None becomes `pub`.

**Out (do not do):**
- Any change of behaviour, name, signature or doc text.
- Splitting `ctx/tests.rs`: it stays whole, so the move is judged by tests
  that don't move.
- Moving the constants. `ARROWS_TEXT` (`"keys.arrows"`) must stay in
  `ctx.rs`: `shuyi.ron:40` lets that file alone name it.
- Moving `struct Ctx`: `tools/doc-entry-points.ron:20` points at `ctx.rs`.
- Any other large file.

**Size:** `pr-size` counts a moved line twice (git sees no rename when one
file becomes nine), so about 1,300 moved lines count as about 2,600. The
completion notes carry the `Size:` line that says so. Don't split the PR
by file: each half would conflict with the other tickets on this file
again.

## Implementation steps

1. Look at the open PRs that touch `crates/ui/src/ctx.rs` (`gh pr list
   --state open`). Start from a `main` that has them, or keep this PR
   short-lived: conflicts are its main risk.
2. Make the files in the table's order, one commit each. Each has a
   `//!` line saying what it holds, its own `use` lines, and one
   `impl<G: GameData> Ctx<G>` block. Build `shuyi-ui` after each.
3. Remove the `use` lines `ctx.rs` no longer needs.
4. Eight ADRs name `crates/ui/src/ctx.rs` in their `Governs:` line: 0040,
   0050, 0131, 0163, 0176, 0198, 0231 and 0246. Where the code an ADR
   rules moved, add its new file to the line (0050's frame cap:
   `crates/ui/src/ctx/settings.rs`). Keep `ctx.rs` where some stays.
5. Search `tools/`, `docs/` and `skills/` for `ui/src/ctx.rs` and fix each
   place that means a function that moved.
6. Check the move: `git diff --color-moved=dimmed-zebra` shows only `use`
   lines, `mod` lines, `impl` lines and `pub(super)` as new.

## Acceptance criteria

- [ ] The public API listing of `shuyi-ui` (`cargo xtask api`) is the same
      before and after: no line added or removed.
- [ ] `crates/ui/src/ctx/tests.rs` and `lang_tests.rs` pass with no change
      but `use` lines.
- [ ] `ctx.rs` is under 1,000 lines, and no new file is over 400.
- [ ] No method became `pub` that wasn't.
- [ ] `cargo run -q -p shuyi-cli -- lint` passes with `shuyi.ron`
      unchanged.
- [ ] Rustdoc builds with `-D warnings`: a doc link from one new file to
      an item of another still resolves.
- [ ] Each of the eight ADRs' `Governs:` lines names the file its code is
      in now, and `cargo xtask check-docs` passes.
- [ ] The completion notes have the `Size:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the existing tests of `Ctx`, unchanged. No new test: nothing new
  happens.
- Build: `shuyi-ui` for `thumbv7em-none-eabihf` (no `std`) and with
  `--no-default-features`, since each new file writes its own `use` lines.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
