---
id: "2298"
title: "`Formats` loads several files of different kinds at once, with every file's errors together"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 2298 — Several files of different kinds, every error at once

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
A game on the short path reads its own part in its `own` function
(ADR-0036): `examples/snake/src/lib.rs`'s `own` (26 code lines) registers
two formats, loads `board.map` and `tuning.ron`, and when either fails
collects both files' errors by hand with a `match` over the two results,
so `cargo shuyi check` shows every problem at once and not the first. The
tutorial's last step (`site/tutorial/10-ship/crates/game/src/level.rs`,
`formats` and `read`) does the same. Every game with two files of its own
writes this `match`.

`Formats::load::<K>(bundle, id) -> Result<K, Vec<ContentError>>`
(`crates/assets/src/format.rs`, line 1108) reads one. 2233 (open) plans an
all-or-nothing helper over a folder of files of one kind; this is files of
different kinds, by name.

## Nick input

None.

## Scope

**In:**
- In `crates/assets/src/format.rs`, a way to load a tuple of kinds by
  their ids, each file's errors kept, and either all of them or every
  error: for example `formats.load_all::<(Board, Tuning)>(bundle,
  [BOARD, TUNING])`, or a small `Loads` collector (`let mut l =
  formats.loads(bundle); let board = l.load::<Board>(BOARD); let tuning
  = l.load::<Tuning>(TUNING); l.finish()?;`). Choose the shape that reads
  best at the call; tuples up to 4 if the first.
- A doc example, and the docs of `Formats::load` pointing to it.
- `examples/snake`'s `own` and the tutorial's `level.rs` moved onto it.
  The tutorial step's text (`site/content/learn/`) follows the code where
  it quotes it.

**Out (do not do):**
- Folders of one kind: 2233.
- Changing `Formats::load`'s results.

## Implementation steps

1. Write it with its doc example.
2. Unit tests: both files good; one bad (its errors only); both bad (both
   files' errors, in the order given).
3. Move snake and the tutorial onto it; their tests pass unchanged.

## Acceptance criteria

- [x] Loading two files of two kinds, both bad, returns both files'
      errors in one `Vec`.
- [x] `examples/snake/src/lib.rs`'s `own` has no `match` over two results.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three cases above.
- Snake's and the tutorial's own tests, unchanged.

## Completion notes

- `Formats::load_all::<T>(bundle, ids)` (`crates/assets/src/format/several.rs`):
  `T` is a tuple of two to four `AssetKind`s, `ids` an array of as many
  ids; each file is found and read as `Formats::load` does, and the
  result is the tuple, or every file's errors in the order of the ids.
  The tuple shape read best at the call (one line, no `Option`s to
  unwrap after a collector's `finish`). The tuples implement a new
  public trait, `format::Kinds` (its `Ids` an array of the tuple's
  length), sealed: a game names it only as a bound, never implements it
  (ADR-0039 §7, decided for this trait).
- Its doc example loads two RON kinds, good and both bad;
  `Formats::load`'s docs point to it. Unit tests: both good, each one
  bad alone (its errors only), both bad (both, in order), and the
  three- and four-kind tuples.
- `examples/snake`'s `own` reads its board and tuning with one
  `load_all` call: the 9-line `match` is gone. Its tests pass unchanged.
- `docs/formats.md` and the book's *Assets and formats* chapter
  (*Reading it through the registry*) say how a few files of different
  kinds are read together.
- Deviation: the tutorial's `level.rs` (`site/tutorial/10-ship`) was not
  moved. It has no `match` over two kinds: `read` loads one level and
  checks it, and `read_all` loads the list first, then each level it
  names (one kind, names known only after the first read), so
  `load_all` doesn't fit either. Its text in `site/content/learn/` is
  unchanged with it. 2921's research counted −6 lines of the tutorial
  for this ticket: its two clauses now say it took none (about 926, not
  920).
- No `Breaking:` line: `load_all` and `Kinds` are additions.
  No `Behaviour:` line: `Formats::load` and Snake's errors are the same.

Book: the chapter *Assets and formats* is updated (`site/content/learn/book/assets-and-formats.md`).
Skills: none, no schema, template, format or problem code changes; the skill pack's examples load one file of each kind.
Follow-ups: none
