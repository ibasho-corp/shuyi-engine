---
id: "3865"
title: "Under run --watch, a file that appears reloads what was missing it: a level a list names, or a new file in a folder the game reads"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3865 — A file that appears reloads what was missing it

## Context

Found by the audit of 2026-12-22, twice, by reading. Step 1 reproduces
it.

**The case.** Under `cargo shuyi run --watch`, a person or an agent saves
`levels.ron` naming a sixth level, and more than a second later
saves `levels/6.map`. The first save reloads the game's own part, which
fails: no such file. The second save is seen by the poller
(`crates/app/src/watch.rs:51` names files it hasn't seen), and nothing
reloads. The error stays over the frame until `levels.ron` is saved
again. The box pusher's last chapter
(`site/content/learn/book/box-pusher/10-ship.md:119`) has its reader add
that very file.

A value reloads when a changed path is among the paths its decode read.
Three gaps leave that set short:

1. **`BasicData` keeps only the files found.** `recorded`
   (`crates/ui/src/basic.rs:109`) uses `bundle::recording`, which gives
   `reads.found` (`crates/assets/src/bundle.rs:1128`). `reload_with`'s doc
   says a failed decode adds "a file the broken one names", and ADR-0164
   §1 says it does so "as `Hot::refresh` does". `Hot` keeps `reads.asked`,
   found or not (`hot.rs:99`, `:131`).
2. **`Formats::load` asks nothing for a missing file.** `Formats::find`
   (`format.rs:1145`) answers from `Bundle::has`, which records nothing.
   So `Hot` misses it too. Its test
   (`a_file_the_broken_decode_asked_for_mends_it_when_it_appears`,
   `crates/assets/tests/it/hot.rs:147`) passes because its toy format
   reads with `cx.text`.
3. **A listing is never recorded.** `files_in` and `files_under`
   (`bundle.rs:822-832`), and so `load_each`, `load_under` and
   `DecodeCx::files_under`, tell nobody. A game whose own part loads
   every file of `levels/` doesn't hear of a new one before a restart.

**From 3894 (done):** gaps 2 and 3 are closed for `Hot` and for the parts
of `ContentParts` (ADR-0333). `bundle::Reads` (private to `shuyi-assets`)
notes the folders listed and every path `has` was asked about, and has
`touched_by` and `extend`; `Hot` keeps one. What is left is `BasicData`:
`Asked` and `asking` can be `Reads` and `reads_of` made public. There, any
change inside a listed folder reloads, and so does one to a file `has` was
asked about; this ticket's narrower rules would change that for `Hot` too.

Reach: only with `run --watch`, and only when the new file is saved more
than one poll (1 s) after what names it. A first load that fails never
starts the game. 2220 and 2269 (done) built the two paths; neither tested
a file missing through the registry.

## Nick input

None.

## Scope

**In:**
- **`bundle::Asked`**, a public type with private fields
  ([ADR-0039](../../docs/adr/0039-public-types-that-can-grow-non-exhaustive-config-and-views-with-constructors-plain-values-left-open.md)):
  what a stretch of code asked a bundle for. It holds the paths asked
  for, found or not, and the folders listed, each with whether it was
  deep and the paths it gave. Its methods: `touched_by(&self, changed:
  &[String]) -> bool`, `extend(&mut self, other: Asked)`, and `files()`
  for `Hot::reads`. `bundle::asking(f) -> (T, Asked)` makes one.
- **What is noted:** `Bundle::has` notes a path when it answers `false` (a
  `true` is followed by a read, or doesn't matter), and `files_in` and
  `files_under` note the folder.
- **`touched_by`** is true when a changed path was asked for, or lies in a
  listed folder and **wasn't in the listing**. A file that was listed and
  not read doesn't reload.
- **One rule for both paths:** `Hot::refresh` and `BasicData::reload` keep
  an `Asked`, replaced after a good decode, extended after a failed one.
- `recording`'s answer stays the files found (2516 relies on it, and
  `tests/it/hot.rs` pins it). The `watch`er still isn't told of a `has`
  or a listing.
- `docs/formats.md`, *Hot reload*, ADR-0164 §1 and the docs of `reload`,
  `has` and `Hot::reads`. They say that an own part listing the whole
  bundle starts over at any file added.
- **Either order with 3414:** if 3414 is done, its limit that an added
  file needs `start` goes for a value that asked for the file or listed
  its folder; if not, nothing to do (3414 writes the limit so).

**Out (do not do):**
- A file deleted: it keeps its last bytes (ADR-0071).
- A new picture or font atlas on the short path: read once, by decision
  (ADR-0164 §1).
- Sounds (4172), and a game paused without focus (4171).
- Keeping the player's place when the own part reloads (3281).

## Implementation steps

1. Write the first two guard tests, and see them fail.
2. `Reads` in `bundle.rs` gains the folders; note them, and the misses of
   `has`; add `Asked` and `asking`. All of it with `std` only, as
   `recording` is.
3. Move `Hot` and `BasicData` onto it.
4. The docs, the ADR's amendment, and the `Behaviour:` line.

## Acceptance criteria

- [ ] **Guard:** a `Hot` and a `BasicData` whose own part loads a missing
      file with `Formats::load`: after `Bundle::replace` puts the file
      there, a refresh with that path alone gives `Reloaded`.
- [ ] The same with the file asked for without its extension.
- [ ] An own part over `load_under("levels")` sees a second level put in
      `levels/`, and one in `levels/bonus/`; one over `load_each` sees
      only the first.
- [ ] A change to a file that was listed and not read reloads nothing.
- [ ] In the Harness (`crates/platform/tests/it/basic_reload.rs`), the
      error over the frame goes when the missing map is changed in.
- [ ] `recording`'s tests pass unchanged.
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `touched_by` for a path asked for, a folder shallow and deep, a
  path beside the folder (`levelsx/a`), and the whole bundle; nested
  `asking`.
- Integration: `Hot`, `BasicData` and the Harness, as above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
