---
id: "2558"
title: "import and patch read a short-path game's keymap, English and palette as the game loads them, and the game's own kinds too"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2558 — `import` and `patch` read a short-path game's files as the game loads them

## Context

A game on the short path (ADR-0036) loads its files with
`BasicData::<A, T>::formats()` (`crates/ui/src/basic.rs`): the palette
requiring the engine's colours, `KeymapRon::<A>` and `Ron::<English>`
among them. The tools read with other rules. `BasicTools`
(`crates/cli/src/basic.rs`) doesn't override `GameTools::importers`
(`crates/cli/src/game.rs`), so `import` and `patch` try
`Importers::standard()`'s kinds alone, and the grid template's stage
(`Tools::importers`,
`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs`)
adds only its map to those. Two things go wrong.

**A wrong edit of a standard file is written.** `patch` refuses a text
only when a kind that read the old text doesn't read the new one
(`crates/cli/src/contract/patch.rs`, `read_again`). Read from the code
on 2026-12-22, in every game `shuyi new` makes:

- `files/keymap.ron`: no kind reads it, so a mistyped action or key is
  written with `ok: true`. The answer's `limits` say it was only checked
  to parse as RON;
- `files/en.ron`: no kind reads it either (the `names` kind refuses the
  braces in its values), so a number in a value's place is written the
  same way;
- `files/palette.ron`: `Formats::standard()`'s palette requires no
  colour, so removing an engine colour (`background`) is written with no
  limit at all.

The game then can't load. The mistake shows at the next `check` or
`verify`, which builds the game's crate again first, as its files are
embedded in it. Hello, Grid registers the keymap kind itself
(`examples/hello-grid/src/tools.rs`), which hid the gap.

**A kind of the game's own can't be read.** Found by the skill pack's
authors (1134), writing `shuyi-cinematic`'s worked example. A short-path
game reads a cinematic of its own shot kinds in its stage's `own`
function, so `cargo shuyi check` sees its problems. But `cargo shuyi
import crates/game/files/intro.ron` answers that no format reads it.
ADR-0036 says a game grows by adding a part, not by writing all of
`GameTools` for one method.

Amended 2026-12-22 (audit): the keymap, English and palette kinds joined
the scope, and "import answers as today" went, as it locked the fault in.

## Nick input

None.

## Scope

**In:**
- **`BasicTools`' own `importers()`** (`crates/cli/src/basic.rs`):
  `Importers::standard()` (which registers `SaveBundleRon` too, so don't
  start from `BasicData::formats()` alone), with:
  - `KeymapRon::<A>` registered and the `KeymapDef<A>` kind, as Hello,
    Grid does. This is the required part;
  - `Ron::<English>` and the `English` kind, for the file named
    `ENGLISH_RON` (`en.ron`) alone. English is any map of strings, so
    unlimited it would read `palette.ron` too, and `import` would add
    "it reads as 2 kinds";
  - the palette requiring the engine's colours, for the file named
    `PALETTE_RON` alone. Any other palette keeps the standard format:
    under the strict one, `import` would refuse a second palette without
    the engine's colours, and `patch` would read it as plain RON.
  The rule by file name is one small private format in `basic.rs` that
  wraps another and looks at `AssetPath::name()` (`patch` and `import`
  give a format the bare file name, `FileCx::new`).
- **`BasicTools::with_importers(self, add: fn(Importers) -> Importers) ->
  Self`**, one more of the builder's `with_…` methods (3465): the game's
  own formats and kinds, added on top of the ones above. A bare name
  that a `GameTools` method has, such as `importers`, would shadow it.
  The function goes in a private field, so this is no break. A game
  adds its kind with
  `importers.formats.register(CinematicRon::<Shot>::new())`, then
  `importers.kind::<CinematicFile<Shot>>(|c| format!("{} shot(s)",
  c.shots.len()))`.
- **The grid stage's `Tools::importers`** starts from
  `self.basic().importers()` in place of `Importers::standard()`, and
  adds its map kind to that.
- `check` is unchanged: a short-path game's own part is checked by its
  `own` function, as today (a test keeps that true).
- **Docs:**
  - the crate docs of `basic.rs`, and `docs/contract.md`'s *What a game
    gives* (the short path's paragraph and the `importers` row): what the
    short path's importers read, and how a game adds its own kinds.
    `patch`'s section says what stays `check`'s job: an `en.ron`
    placeholder naming no action, the font atlas's glyphs, and rules
    across files;
  - `skills/shuyi-cinematic/SKILL.md` gets a step after "Read the file
    and check it": give `import` the game's kind with
    `BasicTools::new(crate::game()).with_importers(…)` in `stages::tools()`,
    so `cargo shuyi import crates/game/files/intro.ron` reads the file
    and names its errors. Its worked example (`example.ron`,
    `example/stages.rs`) adds the call and an `import` step expecting
    the game's kind in `/result/read_as`. `check-skills` passes, and
    the example passes in CI's `skills` job.
- **For the game:** a `Behaviour:` line: `patch` refuses an edit of a
  short-path game's keymap, English or palette that the game couldn't
  load. No API breaks.
- **Either order with 2517:** if 2517 is done, `BasicTools::importers()`
  and the grid stage already read the keymap: keep one registration of
  it, add the rest, and run the game's `add` on top of them all; if not,
  nothing to do (2517 then adds only what is missing).
- **Either order with 3808:** if 3808 is done, `BasicTools::picture`
  paints the frame with the game's own formats that `with_importers`
  gives, through 3808's `frame_png::Painter` constructor that takes
  formats; if not, nothing to do (3808 does it, by its own clause).
- **Either order with 3811:** if 3811 is done, `BasicTools::importers` runs
  the function given to `BasicGame::formats` on the importers' `formats`
  before `with_importers`' function, so a format registered there isn't
  registered again; if not, nothing to do (3811 does it when it lands).

**Out (do not do):**
- giving `BasicGame` a formats hook (3811 does it);
- reading a game's own kinds in `check --baked` or `bake` (a game that
  bakes writes its own `GameTools::bake`);
- the font atlas requiring `BASIC_GLYPHS` in `import` and `patch`;
- finding and renaming old names in a game's files (2517 does it);
- `shuyi kinds` (2515), which lists the kinds `import` knows.

## Implementation steps

1. Read `crates/cli/src/basic.rs`, `Importers` in
   `crates/cli/src/contract/import.rs`, `BasicData::formats` and the grid
   stage's `Tools`.
2. Write the tests of the three refused edits below, and see them fail.
3. Add the wrapping format, `BasicTools::importers` and
   `with_importers`.
4. Move the grid stage's `Tools::importers` onto
   `self.basic().importers()`, and bless what a template edit changes
   (`crates/cli`'s `plans.golden`).
5. Update the docs, the cinematic skill and its worked example.
6. Run `cargo xtask skill-examples shuyi-cinematic`, and the gates.

## Acceptance criteria

- [x] On `BasicTools`, `patch` refuses each of these with the file
      unchanged on disk: a keymap naming an unknown action, and one
      naming an unknown key (both `SH2008`, with file and line); an
      `en.ron` value that is a number; a `palette.ron` without
      `background`.
- [x] The first of them is refused in a game made from the grid template
      too (its own test).
- [x] A palette under another file name, without the engine's colours,
      still reads as a palette with `import`, and `import` of
      `palette.ron` lists no `english`.
- [x] A short-path game that adds its cinematic kind with
      `BasicTools::with_importers` reads its file with `cargo shuyi import`,
      and a broken one fails with its errors (the cinematic skill's
      worked example).
- [x] **Guard:** a test loads each of the short path's `en.ron`,
      `keymap.ron` and `palette.ron` through `BasicTools`' importers and
      fails when no kind reads one of them.
- [x] `check` still reports the game's own part's problems (a test).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/cli/src/basic/tests.rs`): the refused edits, the guard
  and the second palette above; with an `add` that registers a test
  kind, `importers()` lists that kind after the short path's, and reads
  a file of it.
- Integration: the grid template's `tests/stage.rs`, beside its `import`
  test; `shuyi-cinematic`'s worked example in CI's `skills` job.

## Completion notes

`BasicTools` now gives `import` and `patch` the short path's importers:
the engine's standard kinds, the keymap of the game's actions, the English
of `en.ron` and the engine's colours required of `palette.ron`, each by a
small format by file name (`ByName` in `basic.rs`), with
`BasicTools::with_importers` for the game's own. The grid stage starts from
them. The cinematic skill has the step and its worked example runs
`import`.

Deviations:

- `shuyi_cli::prelude` now re-exports `patch`, `PatchInput`, `PatchOp` and
  `PatchOutput`: the grid template's test of the refused keymap may name
  only the preludes (`check-imports`).
- `import` of a file every claiming kind refuses without a word (`--kind
  english` on another file) says so (`SH2005`): a format by file name lists
  no error of its own, or every broken `.ron` file would list it.
- The tests are in `crates/cli/src/basic/tests/importers.rs`, beside
  `tests.rs`, which 4162 changes too.
- 2517, 3808 and 3811 aren't done, so their clauses change nothing here.

Behaviour: shuyi-cli: `patch` refuses an edit of a short-path game's
keymap, English or `palette.ron` that the game couldn't load, and `import`
reads the first two as `keymap` and `english`; a game that registers its own
keymap format or kind on `BasicTools`' importers now finds one there.

Contract: none, no operation, field or schema changed: `importers` is what
a game gives, and `docs/contract.md` says what the short path's read.

Game: nothing to adopt, the game writes its own `GameTools` and builds its
importers from `Importers::standard()` (`gh search code` for `BasicTools`
and `importers` in its repository).

Coordinated: 4162 (agreed: it adds a type parameter to `BasicTools`; this
adds a field and two methods, and lands second or merges it).
Coordinated: told 3852 (no overlap), 4132, 4628, 4632 and 4640 before the
first edit. 2323, 3811 and 3848 have no live worker and 4637 only waits, so
they weren't told; 3811's own clause already covers
`BasicTools::importers`.

Follow-ups: none
