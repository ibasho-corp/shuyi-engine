---
id: "2247"
title: "Loader errors in one call each: a bundle file's text or its not-found error, an error at an entry's id line, and a duplicate id with its code"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 2247 — Loader errors in one call each

## Context

A request from the game.

1. **The game ticket:** game#1223, content loaders on the engine's error
   helpers
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1223-content-loaders-on-the-engines-error-helpers.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** a loader of a hand-written data file
   fetches it, reports a problem at the entry it is about, and refuses a
   second entry with the same id, each in one call and each with its
   problem code.
3. **The friction numbers:** no friction review: found by the
   game/engine boundary audit of 2026-11-03. The game hand-writes the
   fetch ("file not found in asset bundle" built with `ContentError::new`,
   so without `SH2003`) in 11 loaders, the "at the entry's `id:` line"
   closure 12 times, and the duplicate-id check 6 times, none with
   `SH2009`; about 90 lines in all. This engine's `crates/assets/src/audio.rs`
   writes the same two id patterns (`Check::err`, `new_cue`, `credit`).
4. **The generic shape:** in `shuyi_assets`, a bundle file's shown name
   and text or the right error; an error moved to the line naming a
   needle; and a small per-file helper for RON lists of entries keyed by
   an `id:` field (the shape `audio.rs`, `credits.rs` and `tip.rs` read).
5. **Examples from games that aren't tactics:** a farming game's
   `crops.ron` (two crops with `id: "turnip"`) and a rhythm game's song
   list, each reporting the duplicate at its line with `SH2009`, so
   `shuyi explain` and the tool contract see a coded problem.

**`audio.rs`'s own line search names the wrong entry.** `Check::err`
takes the first line of the whole file that holds `id: "<id>"`:

- groups, sounds, music, pools and credits all have an `id`, and only
  sounds, music and pools share one namespace. A sound `"rain"` on line 5
  and a credit `"rain"` with a refused license on line 18 report the
  credit's error at line 5;
- a duplicate is reported at the first entry, never the second: the test
  `duplicate_ids_are_refused` expects `a.ron:4` for one written on
  line 9;
- `id:"rain"`, with no space, gets no line at all.

An agent that fixes what `file:line` names then edits the wrong entry.
`credits.rs` searches the same way. `quest::parse` already does it right:
it reads each entry's line from the text's tree
(`shuyi_assets::ron_text`), by its list and its place in it. The helper
here does the same.

Amended 2026-12-22 (audit): `Entries` finds an entry by its list and
place, not by the first matching text, so the lines of some errors in
`audio.rs` and `credits.rs` move. The type `all_ok` returns follows 3876.

## Nick input

None.

## Scope

**In:**
- `Bundle::source(&self, path) -> Result<(String, &'static str),
  ContentError>` (`crates/assets/src/bundle.rs`): the shown name
  (`display_path`) and the text; a missing file is
  `ContentError::not_found` (`SH2003`), a file that isn't UTF-8 is
  `NotText`'s error (`SH2002`). `ron::load_ron` uses it.
- `ContentError::near(self, source, needle) -> Self`
  (`crates/assets/src/error.rs`): at `line_of(source, needle)` with no
  column when found, unchanged when not.
- `error::Entries<'a>` (name to taste; `#[non_exhaustive]`, built by
  `Entries::new(file, source, list, kind)`), for the entries of one list
  of a RON file: `list` is the field that holds it (`credits`), or `""`
  when the file is the list. An entry is named by its place in the list,
  which the loader's loop knows:
  - the lines come from `ron_text::parse`, as `quest::parse` takes them:
    entry `at`'s `id` field, or the entry's own first line when it has
    none. The tree is read only when the first error asks. A text or a
    list that isn't there gives an error with no line;
  - `err(at, message)` is the error at that line; `err_id(id, message)`
    the one at the first entry with that id, for a problem found after
    the walk (an unknown parent, a loop of parents) and for a caller that
    kept only the id;
  - `duplicate(at, id)` is "duplicate {kind} id \"{id}\"" at entry `at`,
    the second one, with `codes::DUPLICATE`; `insert_unique(map, key,
    (at, id), value) -> Option<ContentError>` inserts into a `BTreeMap`
    only when `key` is absent and otherwise gives `duplicate`.
- `audio.rs`: `groups`, `sound`, `music`, `pool` and `credit` each report
  through the `Entries` of their own list, and `new_cue`, `groups` and
  `credit` through `duplicate`, now coded `SH2009`. `credits.rs` reports
  through one too, its messages ("the id is used twice") kept. No message
  changes. A line changes where the first match was another entry's; a
  `Behaviour:` line says so.
- **The rest of the same shape in `shuyi-assets`** (the redundancy sweep
  of 2026-11-28, and 3838, merged here; about 100 lines go). No message
  and no line changes:
  - `near` at the other 6 sites that end in `Some(l) => e.at(l, None)`:
    one in `audio/groups.rs` (`duck_err`), one in `audio.rs` (`err_at`),
    two in `names.rs` and two in `voice.rs`;
  - `fn all_ok<T>(value, errors) -> Result<T, Vec<ContentError>>` for the
    sites that end in `if errors.is_empty() { Ok(value) } else {
    Err(errors) }`, and one `#[cfg(test)]` `messages()` for the test
    helpers that only flatten errors. Keep the order in which errors are
    pushed. Not 2233's `all_or_errors`, which maps per-file results.
    **Either order with 3876:** if 3876 is done, `all_ok` returns
    `Result<T, ContentErrors>`; if not, it returns
    `Result<T, Vec<ContentError>>`, and 3876 changes it;
  - one `pub(crate) fn line_u32` in `error.rs` for the four `to_u32`
    copies (`csv.rs`, `import_settings.rs`, `json.rs`, `ron.rs`) and
    `grid_map`'s two conversions of a line number;
  - `palette::line_of_key` written over `line_of`;
  - one `pub(crate) fn third_party_problems` for the credit rules that
    `audio::credit_problems` and `credits::from_source` each check.
- No API break (additions only). The game's PR that moves the pin
  follows this one (game#1223).

**Out (do not do):**
- An empty-id check: the messages' articles differ ("a cue", "an art");
  callers keep their one line.
- Codes and lines on `.dlg` and cinematic errors, and moving the keymap's
  `line_of_quoted` (2237's scope).
- Errors of the audio manifest's ducking rules, which have no id (2343).
- The game's use (game#1223).

## Implementation steps

1. Read `error.rs`, `bundle.rs` (`file`, `display_path`, `NotText`),
   `ron.rs` (`load_ron`), `audio.rs` and `audio/groups.rs` (`Check`),
   `credits.rs`, and `quest.rs` (`parse`, `lines_of`).
2. Add `Bundle::source` and move `load_ron` onto it.
3. Add `ContentError::near` and `Entries`, with doc examples. Share
   `quest.rs`'s `line_at` if it fits.
4. Move `audio.rs`'s `Check` and `credits.rs` onto them. In their tests
   only the lines of duplicates change: in `duplicate_ids_are_refused`,
   from the first entry's to the second's.
5. The sweep.

Expected size (estimated): about 90 production lines added, about 20
removed from `audio.rs`, `credits.rs` and `ron.rs`, and about 100 more by
the sweep; about 130 lines of tests.

## Acceptance criteria

- [x] `Bundle::source` on a missing file gives code `SH2003` and the
      message `NOT_FOUND`; on a non-UTF-8 file, `SH2002`; on a file, its
      shown name and text (unit tests).
- [x] `near` finds the first line holding the needle and leaves an error
      alone when there is none.
- [x] `insert_unique` keeps the first value and gives one `SH2009` error
      at the second entry's `id:` line.
- [x] In the audio manifest, a sound and a credit of one id, and a group
      and a sound of one id, each get their error on their own line,
      whatever order the lists come in. So does an entry written
      `id:"rain"`, and one whose id a comment above it holds.
- [x] `audio.rs`'s duplicate group, cue and credit ids carry `SH2009`, at
      the second entry's line; the messages are the same.
- [x] **Guard:** a test in `error.rs` reads `crates/assets/src` and fails
      on `Some(l) => e.at(l, None)` or a second `fn to_u32`.
- [x] Every existing loader message test passes unchanged, but for the
      line of a duplicate id in `audio.rs`'s and `credits.rs`'s. The
      completion notes have the `Behaviour:` line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `line_u32` at 0, 1 and past `u32::MAX`; `third_party_problems`
  on a credit missing each field.
- Unit: `Bundle::source` (three cases), `near`, `Entries::err`, `err_id`,
  `duplicate` (two neighbours, and two entries on one line),
  `insert_unique`, a list that isn't there, a file that is the list;
  `audio.rs`'s existing tests, plus one asserting the code and the
  shared-id cases above.

## Completion notes

`Bundle::source`, `ContentError::near` and `error::Entries` are in, `audio.rs`,
`credits.rs` and `ron::load_ron` report through them, and the sweep
(`all_ok`, `messages`, `line_u32`, `third_party_problems`, `line_of_key` over
`line_of`) is done. The book's *Assets and formats* chapter says how a game's
own check names a line.

Deviations:

- `Bundle::source` returns the text as `Cow<'static, str>`, not `&'static str`:
  a pack read file by file hands its bytes out owned, as `Bundle::file` does.
- `credits.rs`'s "the id is used twice" stays without a code. No ticket: the
  Scope codes the audio manifest's ids and keeps the credits file's messages.

Coordinated: 3848 (writes against this branch's `line_u32` and `all_ok` in
`csv.rs`, `format.rs`, `json.rs` and `ron.rs`, and lands second).
Coordinated: 2354 (no shared file). Coordinated: 3230 only waits, not told.
Coordinated: 4167 only waits, not told.

Guard: `no_source_file_hand_writes_what_this_module_has` in `error.rs` reads
`crates/assets/src`.

Behaviour: shuyi-assets: a duplicate group, cue or credit id of the audio
manifest, and a repeated id of the credits file, are reported at the second
entry's line, not the first's. Every error of an entry there is at its own
entry, even when another list or a comment holds its id first, or it is written
`id:"x"`. The manifest's duplicate ids carry `SH2009`.

Behaviour: shuyi-assets: `load_ron` on a file that isn't UTF-8 says "file is not
valid UTF-8" (`SH2002`), not that the file is missing.

Formats: none, `format.rs` changed only how it returns its errors (`all_ok`).

Skills: none, no format, schema or problem code changed.

Game: game#1223

Follow-ups: none

## Progress

Paused 2026-12-28 (course wound down). Code, tests, book, clauses in 3856 and
3876, and Completion notes are written. Nothing is pushed, no PR is open.

Run and passed: `cargo test -p shuyi-assets --all-features` (before the last
`bundle.rs` test, which passed alone), clippy of `shuyi-assets` with
`-D warnings`, `cargo doc` of it, `cargo xtask api` (ok), `ticket-lint`,
`docs-rules`, `pr-size` (1,191 counted lines, before the last commit), and
`gates --fast`'s fmt, typos, ticket-lint and engine lint.

Failed: `gates --fast`'s `imports` gate: the book's new paragraph in
`site/content/learn/book/assets-and-formats.md` (line 132) names
`shuyi::assets::error::Entries`, past the preludes. Its "base fails too" line is
from the same file text, so treat it as ours. Fix: name it through a prelude or
as a crate and one name its prelude holds, or allow it in `tools/imports.ron`
with why.

Not run: the `gates --fast` gates after `imports`, tests of dependents, CI.

Next: fix that line; set `status: done`, `completed:`, delete this section and
`git mv` to `tickets/done/`; merge `origin/main` (it has #1177, #1178, #1180);
rerun `gates --fast`; then report, push (the conductor's note: plain
`git push` if `land` queues), open the PR with Auto-fix on, wait for CI.
Coordinated peers are in the Completion notes; also told 3811 (shares
`image.rs`, `pack/tests.rs` and the book chapter; it lands second) and 3848
(writes against ca3ee45cc; tell it if `csv.rs`, `csv/tests.rs`, `format.rs`,
`json.rs` or `ron.rs` change again).
