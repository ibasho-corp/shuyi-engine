---
id: "3822"
title: Dialogue files are written back without losing comments or layout
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3822 — Dialogue files are written back without losing comments or layout

## Context

Split off 2273 at its **Split:** line ("past 900 lines, split off the
`.dlg` half"): 2273 shipped `MapText::write_back`
(`crates/assets/src/grid_map/write.rs`), which writes a changed map into
the text it was read from and keeps its comments, and left the `.dlg`
half here, with its Scope unchanged. Blocked by none.

A tool that changes a scene has to write the file back: an agent that
fixes a line, a writer's tool, `shuyi patch` on a `.dlg` file (3783).
Today the only writer is `print_scene` (`crates/assets/src/dialogue.rs`),
which writes one scene from scratch. A file holds several scenes, `#`
comments and blank lines (`dialogue/parse.rs`, `Parser::line`), long
lines continued on indented lines, and `@delivery` lines, which are not
steps: the parser folds them into each line's `direction`.
`print_scene` keeps none of that. `examples/hello-grid/files/intro.dlg`
opens with six comment lines.

What the parser gives (checked 2026-12-13, at `5c27883b6`):

- `ParsedScene` (`dialogue/parse.rs`) records where things are:
  `ParsedScene::line` is the `@scene` line, `Lines::steps` the start line
  of each step, and `PartLines::line` the line of each option, `@if` and
  `@else` (the `@if`'s own line when there is no `@else`). It has no end
  lines, and no `@end` line. `Lines` is `#[non_exhaustive]` (2273 said it
  wasn't), so a field could be added without a break, but its fields are
  public and serialized (`Serialize`), so this ticket keeps the end lines
  crate-private instead.
- Line ids (`LineId`, `dialogue/line_id.rs`) are made from each line's
  speaker and text by `Scene::assign_line_ids`, with `_2`, `_3` on
  repeats in one scene. A changed text earlier in a scene can change a
  later identical line's suffix, so steps are compared with their ids
  cleared (as `dialogue/tests.rs`'s `bare` does), never by id.
- The `@delivery` in force (`Parser::delivery`): `@scene` clears it;
  `@delivery <d>` sets it and `@delivery clear` clears it; a `@choice`
  remembers the one in force when it opens, and each `* option` line,
  `@else`, `@endchoice` and `@endif` puts it back. So a `@delivery` line
  inside a block's part reaches only the rest of that part.
- A continuation line is any indented line (past two spaces inside a
  `@choice`) after a speech or narration line, with blank and `#`
  comment lines allowed between them: a step's own lines need not be one
  run of lines.
- `print_step` (private, `dialogue.rs`) writes `@choice` and its `*`
  lines with no indent and reactions at two spaces; an `@if` block's
  lines at the indent it is given. A `@choice` can't be in a reaction,
  so it is always at no indent.

## Nick input

None.

## Scope

**In:**
- `dialogue::write_scene::<D>(file, source, scene) -> Result<String,
  WriteError>` and `dialogue::remove_scene::<D>(file, source, id)`, in a
  new `crates/assets/src/dialogue/write.rs`, for `D: Directive +
  PartialEq`:
  - `write_scene` finds the scene with `scene.id` in `source`. If there
    is none, it adds `print_scene(scene)` at the end of the file, after
    one blank line.
  - Otherwise it lines up the old steps with the new ones by their
    longest common subsequence (a fixed tie rule: keep the earlier old
    step), steps compared with their line ids cleared. A step that is the
    same keeps its source lines byte for byte. A removed step loses its
    own lines. A new step is written at its list's indent, right after
    the own lines of the step before it (after the list's opening line
    when it is first). An old and a new step left between the same two
    kept steps are paired in order, as a changed step, written where the
    old one started.
  - A step's own lines are its start line, its continuation lines, and
    for a block every line to its `@endchoice` or `@endif` but its
    comment and blank lines. Comment lines, blank lines and the
    `@delivery` lines between steps are no step's, and they stay.
  - A block's `@delivery` lines are its own: they reach only its parts
    (the parser puts the outer delivery back at each `* option`,
    `@else`, `@endchoice` and `@endif`), so they go with a removed block
    and change no line after it. Its comment and blank lines stay where
    they were, between the outer list's steps; a block written whole is
    written where it started, after them.
  - A `Choice` with as many options as before, an `If` on the same
    character, or an `IfTest` on the same test, is lined up inside: each
    option's `* tone: text` line is rewritten only if its tone or text
    changed, and each part's steps are lined up as above. `@else` is
    added before `@endif` when `otherwise` stops being empty, and removed
    when it becomes empty, with the own lines of its part's steps and the
    part's `@delivery` lines; the part's comment and blank lines stay,
    before the `@endif`. Any
    other changed block is written whole.
  - A written speech or narration line names its direction only when it
    differs from the `@delivery` in force at that place in the file. A
    line with no direction under a `@delivery` is written between a
    `@delivery clear` and a line putting the old delivery back. A block
    written whole is written the same way, its parts starting from the
    delivery in force where it stands. `print_step` itself is unchanged:
    the writer clears a step's direction when it equals the delivery,
    and calls it.
  - A changed line that was continued over several lines is written on
    one line. Its continuation lines go.
  - New lines end as the file's first line does (`\r\n` too).
  - `remove_scene` takes out the lines from `@scene id` to its `@end`,
    and the one blank line after them if there is one. A scene that
    isn't there is a `WriteError`.
  - `WriteError` (`#[non_exhaustive]` enum, with `Display`): the source
    doesn't parse (its `ContentError`s, from `parse_dlg_file`); no scene
    with that id (for `remove_scene`). Named as `grid_map::WriteError`
    is, in its own module.
- The step end lines come from a crate-private helper in `write.rs` (or
  a crate-private record the parser fills). `Lines` and `PartLines`
  don't change. Settled (the cold read of 2026-12-13): the parser records
  no end line, so the helper scans the source's lines from each start
  line `Lines` gives. A block's end is the first `@endchoice` after its
  `@choice` (a `@choice` can't nest), or the `@endif` that closes its
  `@if` counting every `@if`/`@endif` line between, whatever its indent.
  The `@end` of a scene is the first `@end` line after its `@scene`.
- Settled with it:
  - `file` is the name `parse_dlg_file::<D>(file, source)` reports the
    source's problems under. Any `ContentError` from it is
    `WriteError::Parse`; of two scenes with one id, the first is edited.
  - A `@delivery` line is allowed at a reaction's two-space indent
    (`Parser::line` sends it to `statement`, then `delivery_line`).
  - A scene is added after one blank line: a source with no final line
    end gets one first; one that already ends in a blank line gets no
    second; an empty source gets the scene alone.
  - `remove_scene` keeps the comment lines above `@scene`; those inside
    the scene go with it.
  - The new items are re-exported from `dialogue`
    (`dialogue::{write_scene, remove_scene, WriteError}`), as
    `grid_map::WriteError` is from `grid_map`.
- Everything is `no_std` with `alloc`, like the rest of `shuyi-assets`,
  and pure: text in, text out.
- The module docs of `dialogue` name `write_scene` beside `print_scene`;
  `docs/formats.md`'s *Writing a hand-written file back* (2273) gains the
  `.dlg` writer.
- No API break: only new items. `print_scene` stays as it is.

**Out (do not do):**
- `Encode` for `Dlg`: `Encode::encode` can't fail; a fresh scene is
  `print_scene`, as today.
- The map's writer: 2273 (done).
- New `.dlg` syntax. 2140 (done) added `@set` and `@if <test>` over
  story variables, written back through `print_step`, so this code
  covers them with no change; a file's `@var` lines are outside any
  scene, and `print_vars` writes them.
- `shuyi patch` on a `.dlg` file: 3783, which waits for this ticket.
- Fuzzing the new functions in CI (2020 covers the registered formats).

**Estimated size:** about 1,000 lines (code 500, tests 420, docs 80).

**Split:** past 900 lines, split off `remove_scene` and the `@delivery`
rule (a line with no direction under a delivery is a `WriteError`
instead) into a new ticket.

## Implementation steps

1. Read `dialogue/parse.rs` (`Parser::line`, `continuation`,
   `delivery_line`, `choice_line`, `else_if`, `add_block`),
   `dialogue.rs` (`print_scene`, `print_step`, `print_if`) and 2273's
   `grid_map/write.rs` for the shape of a writer and its error.
2. Add `dialogue/write.rs`: the step-span helper (own lines and block
   ends, from the source's lines and the `ParsedScene`'s `Lines`), the
   delivery in force at a line, the alignment, `write_scene`,
   `remove_scene` and `WriteError`. Re-export them from `dialogue`.
3. Tests in `dialogue/write/tests.rs`; make the generators of
   `dialogue/tests.rs` (`arb_step`, `arb_id`) `pub(super)` for them.
4. Docs: the `dialogue` module docs, and `docs/formats.md`.

## Acceptance criteria

- [x] On Hello, Grid's `intro.dlg`, changing the text of the second
      `guide:` line changes only that line, and the six comment lines
      stay.
- [x] Adding a narration step after `@left guide calm` adds exactly one
      line, right after it.
- [x] Emptying the `@if` block's `otherwise` removes the `@else` line
      and the narration under it, and keeps `@if guide`, its line and
      `@endif`.
- [x] A changed line under `@delivery low` whose direction is `low` is
      written with no `(low)`.
- [x] A line continued over two lines, with a comment between them, is
      written on one line when its text changes, and the comment stays.
- [x] `write_scene` with a new id adds the scene at the end, after one
      blank line; `remove_scene` takes a scene out and keeps the scenes
      around it byte for byte; a missing id is `WriteError`.
- [x] Property: `write_scene(source, scene)` for a scene of the file
      returns `source` unchanged.
- [x] Property: whatever the edit, the output parses to the asked-for
      scene (line ids aside), every comment line of the source stays,
      and nothing panics on random text.
- [x] `shuyi-assets` builds with `--no-default-features`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each acceptance case above, on `intro.dlg` and on small
  hand-written sources; every `WriteError`.
- Property: write-back of what was read is the identity; random edits
  of random scenes (`dialogue/tests.rs`'s `arb_step`), written into a
  source made by `print_scene` with comment and `@delivery` lines added
  between its steps, parse to the asked-for scene and keep every comment
  line.

## Completion notes

Added `crates/assets/src/dialogue/write.rs`: `write_scene`,
`remove_scene` and `WriteError` (`Parse`, `NoScene`), re-exported from
`dialogue`, as the Scope says. The step spans come from a crate-private
scan from the start lines `Lines` gives (a block's end is its
`@endchoice`, or the `@endif` counting the `@if`s between); `Lines` and
`PartLines` are unchanged. The `@delivery` in force after each line is
replayed from the source with the parser's rules, so a new or changed
line names its direction only where it differs, and a line with none
under a delivery is written between `@delivery clear` and the delivery
put back. The old and new steps are lined up by a table of their
longest common subsequence after their common start (so a scene written
back unchanged fills none), and lists whose table would pass 4,194,304
cells (two of about 2,000 steps that differ at the start) place by
place, keeping the steps alike at one place, in bounded memory. The
delivery in force after each line is a part of its `@delivery` line,
never a copy. The `@if <test>` text
that `print_step` wrote inline is now a private `if_test`, shared with
the writer. `REACTION_INDENT` (`parse.rs`) is `pub(super)` for the
writer.

A direction a line's ( ) can't hold (a `:` in a speech line's, which
ends at the first `:`; `):` in a narration line's) is written as a
`@delivery` of that line alone, by the writer and by `print_step`: the
parser takes such a direction from a `@delivery` line, and `print_scene`
wrote it inline, where a speech line failed to parse and a narration
line read back as another direction and text (CodeRabbit's review of
#947). The class is every writer of a line's direction: `print_step`
(and `print_scene` through it) and the writer's `write_step`, both
fixed.

Guard: `every_direction_reads_back` (`dialogue/tests/write.rs`) prints and
writes scenes whose lines, at every depth, carry directions with `( )`,
`:` and `):`, and reads each back; the edit property's `@delivery` lines
and edited directions hold them too.

Tests: `dialogue/tests/write.rs` (31): each acceptance case on Hello,
Grid's `intro.dlg` and on small sources, the tie rule, a continued
reaction line, an `@if <test>` block's `@delivery` kept inside and put
back after it, a comment at no indent in a `@choice`, a removed block's
deliveries, a block of another shape written whole, a scene built with
no line ids and a choice and an `@if` block of one moved, an empty `@else` kept, directions its lines' ( ) can't hold (with and without a delivery
in force), `\r\n`, adding and
removing scenes, and both `WriteError`s; four properties (write-back of
what was read is the identity; random edits of random scenes, in sources
with comment and `@delivery` lines between their steps and a second
scene after, read back as asked and keep every comment and the other
scene; random `.dlg`-like text is written into when it parses and
refused with its problems when it doesn't; every direction reads back),
run at 4,000 to 5,000 cases locally once. `dialogue/write/tests.rs` (4):
the alignment keeps a longest common subsequence (against brute force),
its tie rule, and the table's bound on both sides of it and past its
last row and column. The tests'
`arb_step` no longer makes a `@left clear …` portrait or a `@music stop`
cue, which read back as other steps.

Deviations:
- The writer's tests are in `dialogue/tests/write.rs`, a child of the
  dialogue tests as 2273's `grid_map/tests/write.rs` is: `arb_step`,
  `arb_id` and `bare` are reached there as they are, so none was made
  `pub(super)` (step 3). `dialogue/write/tests.rs` holds the tests of
  the private alignment.
- `print_step` changed (the directions above), though the Scope kept it
  as it was: it wrote lines that didn't read back.
- A block written whole goes in place of its old closing line, after the
  comment lines it held, which is "where it started, after them" once its
  own lines are gone.

Size: 1,853 counted lines (code 915, tests 910, docs 28),
against the estimate of 1,000; not split. The ticket's split point
(`remove_scene` and the `@delivery` rule, past 900) was passed with that
code finished and tested, and what came after it is the review of this
same code: tests CI's mutants job asked for, the direction fix and its
guard, and the bounded alignment. None of it lands apart from the writer
it tests and fixes (work-ticket §3, *A split keeps finished work*).

Updated 3783: its context says 3822 is done, and its `status` is `todo`,
its last blocker done (it names the two functions
it uses).

No break: only new items (`dialogue::write_scene`, `remove_scene`,
`WriteError`).

Behaviour: shuyi-assets: `dialogue::print_scene` writes a line whose
direction its ( ) can't hold (a `:` in a speech line's, `):` in a
narration line's) between `@delivery <direction>` and `@delivery clear`;
it wrote it inline, where it didn't read back. Every other line prints
as it did.

The game (`gh search code --repo ibasho-corp/visions-of-shuyi
'print_scene'`) calls `print_scene` in `crates/content/src/dialogue.rs`;
it sees the change only for such a direction, which it couldn't read
back before.

Book: none, the book teaches reading a `.dlg` file, not writing one back;
`docs/formats.md` (*Writing a hand-written file back*) and the `dialogue`
module docs hold the writer.

Skills: none, the `shuyi-dialogue` skill teaches writing and playing
scenes; a tool reaches the writer through `shuyi patch` on a `.dlg` file,
3783's, which documents it where agents read it.

Coordinated: 3823 (#946 adds a paragraph to `docs/formats.md`'s *Editing a
RON file keeping its comments*, apart from this ticket's; the second to
land keeps both. The `.dlg` writer doesn't use `ron_text`)

Follow-ups: none
