---
id: "2273"
title: Grid maps are written back without losing comments or layout
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2244"]
nick_input: none
completed: 2026-12-13
---

# 2273 — Grid maps are written back without losing comments or layout

## Context

Found by the blind-spot audit of 2026-11-22 (candidate 33, "no level
editor at any stage", high). A tool that changes a map or a scene has to
write the file back. Today that write throws away what the author wrote
around the data. This is the first step toward a level editor, and it
helps every tool that edits these files now: the autobalance's
`--apply`, an agent that moves a sign, a writer's tool that fixes a line.

What Shuyi has (checked 2026-11-23):

- `.map` (`crates/assets/src/grid_map.rs`) is a RON header, a `---`
  line, then one character per tile. `grid_map::print` writes a whole
  map. It writes the header with `ron::to_string` on one line, so the
  file's comments and its layout go. Hello, Grid's
  `examples/hello-grid/files/stage.map` opens with three `//` comment
  lines, and they would be lost. (The audit said the map format "has no
  writer". It has one, but it is lossy and it is not an `Encode`.)
- `.dlg` (`crates/assets/src/dialogue.rs`) has `print_scene`, which
  writes one scene from scratch. A file holds several scenes, `#`
  comments and blank lines (`dialogue/parse.rs`, `Parser::line`), long
  lines continued on indented lines, and `@delivery` lines, which are
  not steps: the parser folds them into each line's `direction`.
  `print_scene` keeps none of that. `examples/hello-grid/files/intro.dlg`
  opens with six comment lines.
- `ParsedScene` (`dialogue/parse.rs`) already records where things are:
  `Lines::steps` is the start line of each step, and `PartLines::line`
  the line of each option, `@if` and `@else`. It has no end lines.
  `Lines` is a public struct that is not `#[non_exhaustive]`, so a new
  field on it would break the API.
- The only `Encode` impls are `OneBitFile` (`bitmap.rs`),
  `SaveBundleRon` (`crates/ui/src/storage/bundle.rs`) and a test's
  `TxtImg`. 2218 writes `Encode` for five RON formats and leaves `.dlg`
  and `.map` out because "their files hold comments and layout a writer
  would lose; a ticket of their own if wanted". This is that ticket.
- 2244 (done) moved the comment-keeping RON span parser out of
  `shuyi new` into `shuyi_assets::ron_text`, with `set_field` and
  `append_to_list`. Its Out left "editing a map entry by key". A
  map's `legend` and `features` are RON maps keyed by a character and
  by `(x, y)`, so this ticket adds those edits to `ron_text`.
- The engine's skill pack, `skills/shuyi-balance-bots/references/autobalance.md`,
  shows an autobalance `--apply` that writes the stage with
  `grid_map::print`, and says it "doesn't keep the file's comments".
- The game (pin `50472bbc`) wraps `grid_map::print` in its own
  `print_map` (`gh search code --repo ibasho-corp/visions-of-shuyi
  'grid_map::print'` finds `crates/content/src/map.rs`) and uses
  `print_scene` in round-trip tests (`crates/content/src/dialogue.rs`).
  Nothing here changes either, so the game keeps building.

Other engines: Godot and Unity keep a scene file's layout stable when
the editor saves one; Tiled and LDtk rewrite the whole file. A text-first
engine whose files are written by hand needs the first.

## Nick input

None.

## Scope

**In:**
- **From 3417 (done):** `shuyi_assets::ron_text` has `set_entry(text,
  path, key, value)` and `remove_entry(text, path, key)` on the RON map
  at `path`, with this ticket's key rule: a key matches when its text
  equals `key` with the white space outside strings and character
  literals taken out of both, so `(1, 8)` matches `(1,8)`. `set_entry`
  replaces a value's span, or adds `key: value` after the last entry.
  `remove_entry` takes out the entry with its comma, and its lines when
  it sat alone on them (the comment lines above it stay); a path with no
  map, or no such entry, is an `EditError`. Call them; step 2 is done.
  The contract's `patch` operation is 3773's (done); its path for `.map`
  and `.dlg` files through this ticket's `write_back` and 3822's
  `write_scene` is 3783's.
- `MapText::write_back(&self, source, map) -> Result<String,
  WriteError>`, for `T: Copy + Default + PartialEq` and `F: MapFeature +
  PartialEq + Clone`, in `grid_map/write.rs`. It parses
  `source` with the format's own rules, compares it with `map`, and
  changes only what differs:
  - `name` and `look` through `set_field`, the value written by
    `ron::to_string`. A look set back to the default is written in full;
    no field is removed.
  - each `legend` and `features` entry through `set_entry` or
    `remove_entry`. A feature that moves is removed at its old place and
    added at its new one. A map with no `features` field gets one
    (`set_field`). The last feature removed leaves `features: {}`.
  - each tile row. Only a cell whose terrain changed gets a new
    character: `map.legend.char_for` of its terrain. Every other cell
    keeps the character it had, even when two characters stand for one
    terrain. A taller or wider map writes the new cells; a smaller one
    drops them. A row keeps its `\r\n` if it had one. Lines after the
    last row (the parser trims empty ones) stay as they were.
  - `WriteError` (`#[non_exhaustive]` enum, with `Display`): the source
    doesn't parse (its `ContentError`s); a terrain has no character in
    `map.legend` (the tile's `(x, y)`); a name, look or feature that
    doesn't write as RON. `write_back` never invents a
    legend character: the caller adds one to `map.legend.names` and
    `terrains`, and `write_back` writes it as a new entry.
- **Split to 3822:** the `.dlg` half (`dialogue::write_scene`,
  `remove_scene`, their `WriteError`, the step-span helper), with its
  Scope as it was here, at this ticket's **Split:** line.
- Everything is `no_std` with `alloc`, like the rest of `shuyi-assets`,
  and pure: text in, text out.
- The skill pack's `autobalance.md` example writes the stage with
  `MapText::write_back`, and its note about lost comments goes.
- No API break: only new items. `print` stays as it is. The game may
  move its `print_map` to `write_back` in a ticket of its own; no game PR
  has to follow this one.

**Out (do not do):**
- The `.dlg` writer: 3822.
- `Encode` for `MapText` or `Dlg`. `Encode::encode` can't fail, and
  `print` returns `None` for a tile whose terrain has no character. A
  fresh map or scene is `print` or `print_scene`, as today. 2218 writes
  `Encode` for the RON formats only.
- A tile painter, a legend palette or a map editor window: the editor
  is parked (2506, 2507).
- Reading Tiled and LDtk maps (1124, parked) or writing them.
- Keymaps and cinematics: 2244's `set_field` and `append_to_list` cover
  their RON when a tool needs it.
- New `.dlg` syntax. 2140 (done) added `@set` and `@if <test>` over
  story variables, written back through `print_step`, so this code
  covers them with no change; a file's `@var` lines are outside any
  scene, and `print_vars` writes them.
- Bringing files up to a newer form of a format: 2517 does that at
  token spans, and it leaves `.dlg` and the map's tile rows out.
- Fuzzing the new functions in CI (2020 covers the registered formats).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100),
for the map half. It was about 1,600 with the `.dlg` half, which went
to 3822 at this ticket's split point (past 900 lines).

## Implementation steps

1. Read `crates/assets/src/ron_text.rs` (2244), `grid_map.rs` with its
   tests, `dialogue.rs` (`print_scene`, `print_step`) and
   `dialogue/parse.rs` (`Parser::line`, the continuation rule, how
   `@delivery` is folded into `direction`).
2. (Done by 3417: `ron_text::set_entry` and `remove_entry`, tested in
   `ron_text/edit/tests.rs`.)
3. Add `MapText::write_back` and the map's `WriteError` in
   `grid_map.rs` (or a `grid_map/write.rs` if the file passes about 700
   lines). Tests in `grid_map/tests.rs`.
4. (Split to 3822: `dialogue/write.rs`.)
5. (Split to 3822: its tests.)
6. Change the snippet in `skills/shuyi-balance-bots/references/autobalance.md`
   and check that the skill pack's worked examples still pass.
7. Docs: in `docs/formats.md`, under *3. Writing back (optional)*, a
   short part on writing a hand-written file back (`write_back`, what
   is kept); the module docs of `grid_map` name it beside `print`.

## Acceptance criteria

- [x] On Hello, Grid's `stage.map`, moving `Hero` from `(1, 8)` to
      `(2, 8)` through `write_back` changes only the `features` line:
      the three comment lines and all ten rows are byte for byte the
      same, and the output parses to the moved map.
- [x] On the same file, setting tile `(2, 1)` to `wall` changes only
      the row `#.........>#`, to `#.#.......>#`.
- [x] A map whose legend has `'.'` and `','` both for `floor` keeps
      every `,` that wasn't changed.
- [x] A tile whose terrain has no character in the legend gives
      `WriteError`, with the tile's `(x, y)`.
- [x] `set_entry` matches `(1,8)` to a key written `(1, 8)`, never a key
      inside a string or a comment, and adds a missing key;
      `remove_entry` takes out the last entry of a map without leaving
      a stray comma.
- [ ] ~~On Hello, Grid's `intro.dlg`, changing the text of the second
      `guide:` line changes only that line, and the six comment lines
      stay.~~ (not done: moved to 3822)
- [ ] ~~Adding a narration step after `@left guide calm` adds exactly one
      line, right after it.~~ (not done: moved to 3822)
- [ ] ~~Emptying the `@if` block's `otherwise` removes the `@else` line
      and the narration under it, and keeps `@if guide`, its line and
      `@endif`.~~ (not done: moved to 3822)
- [ ] ~~A changed line under `@delivery low` whose direction is `low` is
      written with no `(low)`.~~ (not done: moved to 3822)
- [ ] ~~`write_scene` with a new id adds the scene at the end, after one
      blank line; `remove_scene` takes a scene out and keeps the scenes
      around it byte for byte.~~ (not done: moved to 3822)
- [x] Property: `write_back(source, parse(source))` returns `source`
      unchanged.
- [ ] ~~Property: `write_scene(source, scene)` for a scene of the file
      returns `source` unchanged.~~ (not done: moved to 3822)
- [x] Property: whatever the edit, the output parses to the asked-for
      map, and nothing panics on random text.
- [ ] ~~The same for a scene.~~ (not done: moved to 3822)
- [x] `shuyi-assets` builds with `--no-default-features`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each acceptance case above, on `stage.map` and on small
  hand-written sources; `ron_text`'s two new edits; every `WriteError`.
- Property: write-back of what was read is the identity; the output
  parses to what was asked; random edits of random maps (from the
  generator `grid_map/tests.rs` already uses) keep every comment line of
  the source.
- Integration: the skill pack's autobalance example compiles and
  writes a map that keeps its comments.

## Completion notes

What was done:
- `MapText::write_back` and `grid_map::WriteError`, in
  `crates/assets/src/grid_map/write.rs` (`grid_map.rs` would have passed
  700 lines). Tests in `grid_map/tests/write.rs` (a module of
  `grid_map/tests.rs`, to share its `arb_map`): the four `stage.map`
  and hand-written cases, the CRLF identity, every `WriteError`, and
  three properties: write-back of what was read is the identity on a
  header written across lines with comments; any random map written into
  any other's text parses to it and keeps every comment line; random
  text never panics.
- The skill pack's `autobalance.md` writes the stage with
  `MapText::write_back` from the file's own text; its note about lost
  comments is gone.
- `docs/formats.md`: *Writing a hand-written file back*, under *3.
  Writing back (optional)*; the `grid_map` module docs name both
  writers.

Deviations:
- **Split at the ticket's Split line.** The map half came to 560 counted
  lines before the `.dlg` half was started, and the ticket estimated the
  whole at 1,600; past its 900-line valve the `.dlg` half (steps 4 and 5,
  its acceptance cases) went to 3822, with this ticket's `.dlg` Scope
  and the facts its parser reading found (the delivery's scoping, the
  continuation rule across comment lines, line ids compared cleared).
  The title and the criteria say only what shipped; 3783 now waits for
  3822 too, and 2218's Out names it.
- `WriteError` has four variants more than the two the Scope named, each
  typed (CodeRabbit's review of #939): `Value` (a value that doesn't
  write as RON), `Edit` (a header edit `ron_text` refuses, its
  `EditError`), and, from a last check that the text written reads back
  as the asked-for map, `Invalid` (it doesn't read: the map breaks the
  format's rules) and `Mismatch` (it reads as another map: the legend's
  `names` and `terrains` disagree). Every success is a text that reads as
  `map`. A seventh, `CommentLost`, closes the class CodeRabbit found
  layout by layout (a tab, a comma on the next line, a comment before
  that comma): every comment of the header is checked to be still there
  after the edits, and an edit that would take one out (a comment inside
  a changed value, or between a moved entry's key and value) writes
  nothing.
- Entry edits find a key by the value it reads as, not its text: a
  feature written `(+0,0)` is the one at `(0, 0)`, and a key written
  twice (the reader takes the last) is taken out every time. New entries
  are added before old ones are taken out, so a moved feature takes its
  neighbours' indentation. The `//` comment after an entry taken out
  (which `ron_text::remove_entry` takes with it) is first moved to a line
  of its own above the entry, so it stays where the entry was.
- The comment after an entry taken out is found past any white space
  `ron_text::remove_entry` skips (a tab, a form feed), so the two agree
  on which lines keep it.
- A row's line end is one `\n` and one `\r` before it, as the parser
  takes off: a legend's `'\r'` tile before them stays a tile.
- `NoCharacter` holds the tile as a `Pos` (`at`), not two numbers.
- A tile keeps its character only while the map's legend still maps
  that character to the tile's terrain (not only when the terrain is
  unchanged): a legend entry changed or taken out by the caller then
  still writes a map that parses to `map`.
- Removing the last feature with `ron_text::remove_entry` leaves
  `{  }`; `write_back` then sets the field to `{}`, as the Scope asks,
  unless the braces hold a line break or a comment.
- The ticket said `Lines` isn't `#[non_exhaustive]`; it is. Moot here:
  that part is 3822's, whose Context says so.
- The autobalance snippet is documentation: no gate compiles it (it is
  not one of `example.ron`'s steps), as before this ticket. The writer
  it calls is the one the tests above cover; `rules::FORMAT` and
  `rules::TERRAIN_NAMES` are the template's names
  (`templates/shuyi-default/stages/top-down-grid/crates/rules/src/lib.rs`).

Follow-ups: 3822, 3823

Past 1,000 counted lines (1,067) through the review's fixes: it would
split cleanly at the checks that make a write faithful (entries matched
by the key they read as, the comments kept and checked, the read-back,
in `grid_map/write.rs`, and their tests), which fix this PR's own writer
and so stay in it.

- 3823 (from CodeRabbit's review): `ron_text` reads only ASCII white
  space, `ron` more (U+0085), so a header `ron` reads with such a
  character is refused by `write_back` (`WriteError::Edit`), never
  written wrong; a test pins it.

Coordinated: 2180 (both write `docs/formats.md`, at
different places: whichever lands second merges `main` and keeps both)
Coordinated: 2179 (#934 adds one bullet to `docs/formats.md`'s
*Untrusted files*, apart from this ticket's part; the second to land
keeps both)
Coordinated: 3819 (#925 changes how `ron_text` matches raw names; this
ticket passes plain keys and field names, so nothing changes here)

No break: only new items (`MapText::write_back`, `grid_map::WriteError`).
No `Behaviour:` line: nothing existing changed. The game
(`gh search code --repo ibasho-corp/visions-of-shuyi 'grid_map::print'`,
pin `670e4f93`) wraps `grid_map::print` in `crates/content/src/map.rs`,
which stays as it is, and holds a copy of the skill pack's
`autobalance.md`, which the pack's updater moves.

Book: none, the book teaches reading a `.map` file (box-pusher's
`02-board.md`), not writing one back; `docs/formats.md` and the
balance-bots skill hold the writer.
