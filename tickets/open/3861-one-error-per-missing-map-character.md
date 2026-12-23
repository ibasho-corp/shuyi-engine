---
id: "3861"
title: "A map character missing from the legend is one error with its count, and every problem of a .map file the engine finds has a code"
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

# 3861 — A map character missing from the legend is one error

## Context

Found by the audit of 2026-12-22, by reading
`crates/assets/src/grid_map.rs`.

`Rows::parse` pushes one `ContentError` for each **tile** whose character
isn't in the legend (`grid_map.rs:544-554`), and `check` turns each into
a `Problem` with no merge and no bound
(`crates/cli/src/contract/check.rs:126`). `import` prints the same list.

The mistake is one missing legend entry. On the grid template's biggest
map (32 × 32, `FORMAT` in
`templates/shuyi-default/stages/top-down-grid/crates/rules/src/lib.rs:42`)
a wall forgotten in the legend gives 4 × 31 = 124 equal errors for the
border alone, and a floor forgotten gives several hundred, at most 1,024.
At an estimated 40 to 60 tokens a problem, 124 errors are 5,000 to 7,000
tokens that say one thing, and other problems are lost among them.
2792 (done) made the template's `check` list them one by one.

The same loop is a memory amplifier on a file a player hands in. A map
that is too wide or too tall is reported (`:510-529`), and then every
tile is still read. A 4 MiB row of unknown characters makes about
4 million errors, each about 90 bytes and two strings: hundreds of
megabytes. `docs/formats.md`, *Untrusted files*, promises a decode within
the documented limits.

And an agent branches on the code
([ADR-0028](../../docs/adr/0028-problem-codes-a-stable-code-by-class-a-help-line-a-page-and-exit-code-3-for-the-setup.md)),
but these problems of a `.map` have none: no `---` line (no line number
either), a look that isn't one, no tiles, an empty first row, a row of
another width, and a feature outside the map. 2530 (done) coded only some
of the file's checks.

## Nick input

None.

## Scope

**In:**
- **One error a character.** `Rows::parse` gathers the unknown characters
  with the place of the first and how many there are, and after the rows
  pushes one error each, in the order they first appear, with
  `codes::UNKNOWN_NAME` as today:
  - one tile: `'x' is not in the legend, which has '.', '#', '>'`;
  - more: `'x' is not in the legend, which has '.', '#', '>' (124 tiles,
    the first here)`.

  At most 20 of the legend's characters are listed, then `and 6 more`. An
  empty legend says `which is empty`. The text still starts `'x' is not
  in the legend`.
- **A map over its size is refused before its tiles are read**: after the
  width and height checks, `Rows::parse` returns `None` when either
  failed. The rows left are then at most `max_size` squared tiles, so the
  errors of a file are bounded too.
- **Codes**, from the ones there are:

  | Problem | Code |
  | ------- | ---- |
  | no `---` line | `SH2001` parse, at the file's last line |
  | a look that isn't one | `SH2008` unknown name |
  | no tiles, an empty first row, a row of another width | `SH2010` out of range |
  | a feature outside the map | `SH2010` out of range |

  What a game's own `MapFeature::problem` says keeps no code: its words
  are the game's.
- **Either order with 3858** (a character can stand for a terrain and a
  feature, in `pieces`): if 3858 is done, the error lists the pieces'
  characters beside the legend's; if not, nothing to do (3858 adds them).
- `docs/formats.md`'s `.map` section, and the pages of the codes in
  `crates/cli/errors/` where they list examples.
- `Behaviour:` lines: the merged error and its text, the codes, and a map
  over its size reporting only its size.

**Out (do not do):**
- The **places** of a header's problems: a feature's line, a look's or a
  prop's place found by text search (3862 does it).
- The template's own checks and `Stage::new`'s codes (2773 does it).
- A general limit on how many problems an answer holds (3707's budget
  does it), and equal errors in other formats (a CSV's wrong header:
  3859).

## Implementation steps

1. In `Rows::parse`, keep a `BTreeMap<char, (u32, u32, usize)>` and a
   `Vec<char>` of the order seen; push the errors after the loop.
2. Return `None` after the size checks when one failed.
3. Add the codes, and the last line for the missing separator.
4. Change the tests that pin the old text or a `None` code:
   `unknown_legend_char`, `missing_separator` and
   `a_picture_placed_off_the_map_is_reported_where_it_is_written`.
5. Grep the repository for `is not in the legend`, and change what quotes
   the whole line (`crates/cli/web/README.md:274` does). Run the
   `shuyi-stage-grid` skill's worked example.

## Acceptance criteria

- [ ] **Guard:** a 32 × 32 map whose border character isn't in the legend
      gives exactly one error, at its first tile, which says 124 tiles;
      and `check` over such a game answers one problem (contract test).
- [ ] Two unknown characters give two errors, in the order they first
      appear.
- [ ] A property: any text of up to 200 lines gives at most one
      unknown-character error per distinct character.
- [ ] A map one tile too wide whose every tile is unknown gives one error,
      about its width.
- [ ] Each problem in the table has its code, and the missing `---` line
      has a line.
- [ ] The completion notes have the `Behaviour:` lines and a `Guard:`
      line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: one tile, many tiles, two characters, a legend of 26 characters,
  an empty legend; each code; a map over its size.
- Property: the bound on the errors.
- Integration: `check` on a broken map; the skill's worked example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
