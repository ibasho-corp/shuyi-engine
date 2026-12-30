# Hello, Grid

Shuyi Engine's first example: a small grid game made from the engine's
crates alone. A title menu; options with the game's settings (the text speed,
the frame rate, showing it, and the map's look: glyphs or tiles) and the Key bindings
screen; the
engine's player profiles screen; a short
scene; a 12 × 10 stage where you walk your piece (`@`) to the goal (`[]`)
up to four tiles a turn, while a foe (`&`) steps one tile toward you after
each of your moves, and sometimes trips; and a screen that says how it
ended.

![Hello, Grid's stage: your blue @ walks up and right along the maze, then the red & steps toward it](preview.png)

```
cargo run -p hello-grid              # from the repository's root
cargo shuyi run --watch              # from here: a colour saved in files/palette.ron shows, and a picture saved in files/tiles.png
cargo shuyi web --release            # from this folder: the page in dist/web/
cargo test -p hello-grid             # the tests
cargo run -p hello-grid --bin hello-grid-preview -- files   # the writer's dialogue preview over files/
```

## Layout

| Path | What |
| ---- | ---- |
| `src/rules.rs` | The rules, over the engine's `TurnRules` and `Sides`, and a stage's `Tuning` (the foe's trip chance, and how many turns it waits); the foe's mind (`Chase`, a `Bot`); and what a rollout bot plans with: the stage's `Determinize` (the luck redrawn), its `score`, and `Walk`, a plain walker for your piece |
| `src/screens.rs`, `src/screens/stage.rs` | The screens: title, scene, stage, end; the options' rows |
| `src/skin.rs`, `src/map.rs` | The look: each screen's view painted with glyphs; the map's terrains, pieces and both skins |
| `src/lib.rs` | The game's data (`GameData`), loaded from `files/` |
| `src/action.rs`, `src/settings.rs`, `src/sound.rs` | Its actions, its settings, its sounds (`files/sfx/`, written as a few numbers) |
| `src/main.rs` | The binary: what the platform shell needs to know (the default `window` feature) |
| `src/preview.rs`, `src/bin/preview.rs` | The dialogue preview a writer is handed (`hello-grid-preview`): the scenes of a folder's `.dlg` files in the game's text box, read again when one is saved; the tools start it with `--preview` |
| `src/playdate.rs` | The game on the Playdate (the `playdate` feature, without `std`): its data from the pack in the `.pdx` |
| `src/tools.rs`, `examples/tools.rs` | Its tools (`frame-png`, `lang-status`, and the tool contract's `check`, `run`, `scene`, `replay`, `playtest`, `autobalance`, `import`); the knobs an autobalance search turns (`Trip` and `HeadStart`, `shuyi_core::Knob`); and the tool program `shuyi` runs them in |
| `files/` | Embedded: the keymap, palette and its one-bit patterns, English text, scene (`.dlg`), stage (`.map`), sounds (`sfx/*.sfx.ron`), font atlas and tileset. A release export of the desktop or the web builds with `packed` and ships them baked into `hello-grid.pack` beside the program in place (`hello_grid::layer`) |
| `files@playdate/` | Embedded, laid over `files/` on the Playdate alone: the tileset drawn in black and white, and its settings (`dither: none`) |
| `files-src/` | Not embedded: the font the atlas is made from |
| `shuyi.ron` | The project file of the engine's tools |
| `playtest.ron` | The playtest's checks: how often each hero should reach the goal (`cargo shuyi playtest`) |
| `balance.ron` | The autobalance's stage: the tuning it starts from (a foe that never trips) and its band besides `playtest.ron`'s, that the walker sees the foe stumble in 50–70% of tries (`cargo shuyi autobalance`); `--apply` writes the tuning found back here. The game itself plays `rules::Tuning::default` |
| `tests/golden.rs`, `tests/golden/`, `tests/records/` | The golden table: a kept record's hash at every step and its outcome, and each asset's hash, from the files and from a pack baked in the test. It builds without the window (`--no-default-features`), so it runs under wasmtime too |
| `tests/it/` | A playthrough, bots, a playtest and an autobalance search (`balance.rs`: a foe that never trips is tuned until the walker sees it stumble in 50–70% of tries; `autobalance.rs`: the same through the tool contract, on threads), the tool contract, determinism, options and key rebinding, profiles, the files, and pictures as snapshots |

## Files made by the tools

Never edit these by hand; a test fails when one is stale.

- `files/font/` (the atlas of Terminus):
  `cargo shuyi font-atlas files-src/ter-u16n.bdf files/font`. It runs the
  game and keeps every character its text uses (the dialogue's too);
  `cargo shuyi check` names one the atlas lacks.
- `files/tiles.png` (the tileset, from the font and the palette's colors;
  `shuyi.ron` lists the tiles): `cargo shuyi glyph-tiles`.
- `preview.png` (the picture above, which the website's Examples card
  plays too: an APNG of 2 s of the stage, made from `shuyi.ron`'s
  `preview` part): `cargo shuyi frame-png --preview`.
- `shots/` (the book's pictures of the game, each a still frame made from
  its line of `shuyi.ron`'s `shots` part): `cargo shuyi frame-png --shots`,
  or one of them with `--shot <name>`.
- A picture of a frame, to look at: `cargo shuyi frame-png stage.png
  --stage --keys "Enter Up Right"` (`--tiles` for the other look).

## Its tools

From this folder, each with `--json` for an answer a program reads
([`docs/contract.md`](../../docs/contract.md)):

```
cargo shuyi check                                  # every error in files/
cargo shuyi check --target all                     # it fits each target shuyi.ron lists
cargo shuyi run --stage --script "z Right z" --frames 60
cargo shuyi scene --stage                          # the stage's map and state
cargo shuyi playtest --entrant random --tries 30   # a random walker against the foe
cargo shuyi playtest --tries 50                    # each hero against playtest.ron's bands
cargo shuyi playtest --entrant walk --threads 1    # the walker alone, on one thread
cargo shuyi autobalance                            # tune balance.ron's stage into its bands
cargo shuyi autobalance --time 60 --apply          # at most a minute, then write the tuning found
cargo shuyi replay play.ron                        # a bot's record (playtest --json), step by step
cargo shuyi import files/stage.map
cargo shuyi bake --target playdate --sheet sheet.png  # every picture one-bit
```

`tests/it/bots.rs` also plays a rollout hero (`shuyi_core::Rollout`)
against the foe: it tries the tiles nearest the goal on copies of the
stage whose luck is redrawn, and wins far more often than the random
walker.

## Targets

`shuyi.ron` lists the desktop, the web, the Steam Deck and the Playdate, and
`cargo shuyi check --target all` passes on each. On the Deck the 384 × 384
frame is shown at scale 2, so its 16 px text is 32 px. On the Playdate the
console is 50 × 15 cells, its 400 × 240 screen
(`hello_grid::PLAYDATE_CONSOLE`), and `cargo shuyi export playdate` makes a
`.pdx` that opens in the SDK's Simulator
([`docs/targets/playdate.md`](../../docs/targets/playdate.md)).

The controls fit every target, the Playdate too. Every screen declares
the actions it reacts to, and `files/keymap.ron` has a table of buttons
for the Playdate (the d-pad, A and B) and one for the Deck. `check
--target` checks that each screen's required actions (all six) bind to
distinct buttons of the target (ADR-0025). `screens::all` lists the
screens it checks.

Its look fits a black and white screen too. `files/palette@onebit.ron`
gives each color of the palette, by its name, a pattern of 8 × 8 pixels
(ADR-0008 §4), and keeps apart what the colors tell apart: your piece from
the foe, the floor from the walls and the goal. A test checks it as
`check --target` checks a one-bit target. `cargo shuyi frame-png
title.png --target playdate` paints the title as the Playdate would show
it, the top 240 pixels of the frame:
`tests/it/snapshots/it__onebit__title_playdate.snap.png`.

On the Playdate its files come with `files@playdate/` over them
(`hello_grid::bundle`, picked by the platform's target when it runs):
its tileset, drawn by hand in black and white. `cargo shuyi bake
--target playdate` makes every picture a one-bit picture once: the
tileset taken from that folder, the font's picture dithered (the answer
names it, and `--sheet` draws it beside its source).

## Art and licenses

Terminus Font 4.49.1 (`files-src/ter-u16n.bdf`, unmodified, and the atlas
made from it) is under the SIL Open Font License 1.1:
`files/font/Terminus-LICENSE.txt`. Everything else here is the engine's
own: the tileset is the font's glyphs on the palette's colors (and in
black and white in `files@playdate/`), and the sounds are sound effects
written as a few numbers (`files/sfx/*.sfx.ron`), which the game renders
as it loads them.

## Files from the page

The web build plays the files its page hands it in place of its own: a file
the page's `sessionStorage` holds under `shuyi-page-file:files/stage.map`,
set before the page loads (or before a reload), is the stage it plays. When
its data doesn't load with them, every problem goes to the page's parent
frame, or to the console when there is none (`files/stage.map:11:6: 'X' is
not in the legend`), and it plays its own files. The web shell's
[README](../../crates/cli/web/README.md) says how. The website's playground,
`/learn/playground/`, is such a page: it frames this game beside an editor of
each of its text files ([`site/README.md`](../../site/README.md), *The
playground*).

## Debug tools

In a debug build `F2` opens the debug menu, whose "Save session" keeps the
session so far: a file in `sessions/` under the game's data folder, or a download
in the web build. Quitting keeps it too. `cargo shuyi run --session <file>` plays
one. `tests/sessions/stage.session.ron` is kept as a test (`tests/golden.rs`).
Its "Debug view" shows the stage's grid layout (the cells, the map's
bounds, the cursor and each piece's cell), and `cargo shuyi frame-png
out.png --debug grid` pictures it.
