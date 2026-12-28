---
id: "2786"
title: A cookbook of about 25 small tested examples, one task each, and shuyi-audio and shuyi-save skills in the pack
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2786 — A cookbook of about 25 small tested examples, one task each, and shuyi-audio and shuyi-save skills in the pack

## Context

Found by the engine blind-spot audit of 2026-11-23 (finding "No small
single-topic examples"). Someone new to the engine asks "how do I play a
sound" or "how do I save the game", and today the answer is a whole game
or a book chapter.

What there is (read on 2026-11-23):

- `examples/` holds three crates (`hello-grid`, `snake` and `trails`),
  each a whole game. `examples/hello-grid` alone was 9,759 lines of
  `.rs` (`find examples -name '*.rs' | xargs wc -l`, 2026-11-23): not a page
  per task.
- The book (`site/content/learn/book/`, ticket 2802) teaches a concept
  per chapter, with tested code in `site/snippets/src/` (12 files, 2,481
  lines, crate `book-snippets`). Its code is one game, Moon Garden, cut
  into chapters by anchor. It does teach sounds:
  `games-and-screens.md` shows `site/snippets/src/screens.rs`'s chime,
  which calls `ctx.audio.add_sound` and `ctx.audio.play_sound`. But no
  file there is one task a reader can copy whole.
- The tutorial (`site/tutorial/`, `site/exercises/`, ticket 2803) is one
  project in steps.
- The other example-like files are backend probes
  (`crates/app/examples/render_card.rs`, `sound_probe.rs`) and
  `crates/cli/examples/toy.rs`.
- The planned examples are whole genre games, and most are parked
  (1125, 1126, 1127, 2704 and 2735 to 2738, among others).
- The skill pack (`skills/`, ticket 1134) has 19 skills. None is about
  sound or saves: `ls skills/` has no `shuyi-audio` or `shuyi-save`,
  and a grep of `tickets/open` for `shuyi-audio` and `shuyi-save`
  finds nothing.

The engine already has what most recipes need, headless:
`BasicGame::harness()` (`crates/platform/src/basic.rs`) gives a
`Harness` (`crates/platform/src/harness.rs`) with `keys`, `act`, `pad`,
`type_text`, `drop_file`, `wait`, `steps`, `top_screen`, `sounds`,
`audio_log`, `music_log` and `into_storage`. So each recipe can open a
window, and be played by a test with no window.

**One program, not one a recipe.** An `[[example]]` with `test = true` is
a program of its own that links the engine and macroquad. The workspace
takes `examples/*` (`Cargo.toml:2`), so `cargo test --workspace` and each
leg of CI's `test` job would link all of them again after an engine edit.
ADR-0206 counted 99 test programs; about 29 recipes would add 29 more, and
one program with its test build adds 2 (the seconds saved weren't
measured). So the recipes are modules of one program. What it costs:
`cargo run -p cookbook --example <task>`, the form a Rust user expects, is
gone, and the README and each recipe's first lines give the command
instead.

A cookbook is a different shape from the book: one file per task, under
about 120 lines, which a reader or an agent copies whole. 3412 indexes
`examples/` for search, and the website shows them to people as how-to
pages (below, from 2843).

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

Amended 2026-12-22 (audit): the recipes are modules of one program in
place of about 29 linked examples, and the last step runs the fast gates.

## Nick input

None.

## Scope

**In:**
- A new workspace crate, `examples/cookbook/` (package `cookbook`,
  `publish = false`, licence from the workspace). It depends on `shuyi`
  by path, as a game does, and on nothing else but `serde` and `ron`
  where a recipe saves. It is caught by the workspace's `examples/*`
  member glob, so no root `Cargo.toml` change.
- About 25 recipes. Each is one file, whole enough to copy as a game's
  `main.rs`, `examples/cookbook/examples/<task>.rs`:
  - a `//!` doc comment whose first line is the task as a reader asks
    it ("Play a sound when a key is pressed."), then two or three lines
    on what it shows, with its command, `cargo run -p cookbook -- <task>`;
  - its game, `fn game() -> BasicGame<…>`, and `pub fn main()` calling
    `run_game(game())`;
  - a `#[cfg(test)] mod tests` that plays it through `game().harness()`
    and checks what happened by the scene, the state, the screens or the
    sounds asked for, never by cells (`AGENTS.md` rule 9);
  - at most 120 lines, the test included, counted with `wc -l`;
  - actions, never keys, in the game's code (`AGENTS.md` rule 8). The
    harness scripts in tests may name keys.
- **The one program**, `examples/cookbook/src/main.rs`: it includes each
  recipe as a module (`#[path = "../examples/<task>.rs"]`), with a table
  of `(name, main)`. `cargo run -p cookbook -- play_sound` runs that one
  in a window, and with no name, or a wrong one, it prints the list. The
  manifest says `autoexamples = false`, so Cargo builds no example of its
  own, and `cargo test -p cookbook` runs every recipe's tests.
- **Pictures come first** (the audit of 2026-12-21): `draw_a_picture`,
  `move_a_picture` and `animate_a_picture`, each over a small PNG of our
  own and with a headless test. **Either order with 4157:** if 4157 is
  done, they use its one call and `shuyi::prelude::draw`; if not, they use
  `Sprite::new`, and 4157 shortens them.
- Shared files in `examples/cookbook/files/` (English, keymap, palette,
  font), and a recipe's own files in `files/<task>/`, embedded with
  `shuyi::files!`.
- An index, `examples/cookbook/README.md`: a table of task, file and the
  engine's types it uses, grouped (screens and text, input, sound,
  saves and settings, rules and time, files and tools).
- An index test, a unit test of the program (`src/index.rs`, since a test
  in `tests/` can't read a binary's table), that fails when:
  - a file in `examples/` has no row in the README, or a row names a
    missing file;
  - a file is not in the program's table (it would not be compiled);
  - a file is over 120 lines;
  - a file has no `//!` first line.
- A new skill, `skills/shuyi-audio/`: `SKILL.md` (when to use it and
  when not, steps, the problem codes it meets) and a worked example
  `example.ron` run by `cargo xtask skill-examples`. It covers a sound
  made or added at run time (`ctx.audio.add_sound`), `play_sound` and
  `play_sound_at`, music where it plays (`play_music`,
  `play_music_with` and `MusicSwitch`, `stop_music`), the player's
  volumes in the settings, and a test that reads `Harness::sounds` and
  `Harness::audio_log`. The example checks `/result/sounds` from
  `cargo shuyi run`.
- A new skill, `skills/shuyi-save/`: `SKILL.md` and `example.ron`. It
  covers the game's `Storage`, profiles (`Profiles`,
  `crates/ui/src/profiles.rs`), a save type with `SaveFormat` and
  `SaveHeader` (`crates/core/src/save.rs`), settings, files the player
  keeps, bundles, and what to do when a save of another version is
  read. Its example writes a save type, saves and loads it in a test,
  and runs it with a `Cargo(args: ["test", …])` step.
- Both skills listed in `skills/README.md`, and pointing at the
  cookbook's recipes for their task.
- `docs/README.md` (the docs map, the `document` skill) gets a row for
  the cookbook: what it is for, where it lives, who reads it.

- **From 2843 (done): the recipes' how-to pages.** The website's
  *How-to* section is written by `cargo xtask site-data` from the skill
  pack (`crates/xtask/src/how_to.rs`, into `site/content/learn/how-to/`,
  never committed). 2843 ran before the cookbook, so its generator has no
  recipe pages: add them there, one page a recipe of
  `examples/cookbook/examples/<task>.rs`, its title from the `//!` first
  line, the rest of the `//!` comment as text, then the code in a Rust
  block and a link to the file on GitHub, with a unit test in
  `how_to.rs`. They stay out of `llms-full.txt` with the section
  (`extra.skills`).

- **Either order with 3802** (Tunes from text; written 2026-11-28 from the analysis of other engines): 3802 builds beside this ticket and its scope says what it takes from here. If 3802 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3802 does its part when it lands).

- **Either order with 3276** (Save slots for every game; written 2026-11-28): 3276 builds beside this ticket and its scope says what it takes from here. If 3276 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3276 does its part when it lands).

- **Step 10's *Where next*** (`box-pusher/10-ship.md`) links a recipe, or
  a chapter's section, for each idea it gives. **Either order with
  2898:** if 2898 is done, its links to chapters 5, 6 and 7 are there:
  add the recipes' beside them; if not, write both, and 2898 leaves them.

**Out (do not do):**
- Whole genre games: the example tickets (1125, 1126, 1127, 2704, 2739,
  2776, and the parked 27xx ones) build those.
- A recipe for a feature the engine doesn't have yet (Tiled maps, a
  tween library, a timer API in `BasicGame`, and so on). The README
  lists it under "Not yet" with the ticket that builds it. Its ticket
  adds the recipe.
- Doc examples on the entry-point types and the `shuyi` crate root's
  game: 2842 (done).
- Site search: 2893's.
- **From 3412 (done):** add a row to `site/data/how-do-i.toml` for
  each recipe (`go = "example/cookbook/examples/<task>.rs"`, with the
  task phrases from its `//!` line), and run its how-do-I table test
  (`every_how_do_i_row_goes_to_a_chunk_of_the_corpus`,
  `crates/cli/src/contract/docs/tests.rs`). `docs` indexes `examples/`
  by walking it (`crates/cli/build.rs`'s `examples` table), so a recipe
  is found with no other change; its chunk is its `//!` lines and its
  public items' names.
- **From 2225 (done):** `shuyi-audio` and a `sound_from_files` recipe
  use a sound named in the game's `audio.ron` on the short path
  (`BasicData::load` reads it, `run_game` plays it), such as a `.sfx.ron`
  sound effect (`docs/formats.md`, *Sound effects*). Change
  `skills/shuyi-audio/SKILL.md` and its worked example to play one, and
  add the recipe to `examples/cookbook/` with its README row.
- **Either order with 2384:** if 2384 is done, `shuyi-audio` and a
  `music` recipe play music from `audio.ron`'s cues on the short path;
  if not, `shuyi-audio` teaches music only for a game that writes its
  own `GameData` with its manifest (as Hello, Grid does) and says that
  music on the short path waits for 2384 (2384 adds that section and
  the recipe).
- **Either order with 4071:** if 4071 is done, move the sound and music
  rows of `site/data/how-do-i.toml` from `skill/shuyi-new-game#sounds`
  and `games-and-screens.md#the-context` to `shuyi-audio`'s sections,
  and change the two tests in `crates/cli/src/contract/docs/tests.rs`
  that name the old target; if not, point the rows there all the same,
  and 4071 keeps them.
- **From 4316 (done):** `shuyi-save` and the save recipe keep a typed save
  with `shuyi::ui::storage::KeptSave` (`read`, `write`, and
  `allow_overwrite` when the player starts over) and check it with
  `shuyi::assets::ron::check_saved_forms`, as the book's saves chapter
  does. The `shuyi-test` skill already shows the test: link it.
- **Either order with 2110:** if 2110 is done, `shuyi-save` teaches its
  migration chain and golden fixtures, and a `save_migrate` recipe
  shows one step; if not, `shuyi-save` says a save of another version is
  refused today and that migrations wait for 2110 (2110 adds that
  section and the recipe).
- No change to any engine crate's public API. A recipe that finds a gap
  writes a ticket (the `write-ticket` skill) and is left out.

**Estimated size:** about 4,400 lines (code 2,600, tests 900, docs 900).
The 120-line cap bounds the recipes at 3,000; the rest is doubled.

**Split:** past 900 lines. The first PR is a starter: the crate, the index test and about
seven recipes (`draw_a_picture`, `move_a_picture`, `animate_a_picture`,
`hello_screen`, `move_with_actions`, `play_sound` and `save_and_load`),
about 900 lines. Past 900 lines, split the other recipes into one new
ticket and step 7 (the two skills) into another.

## Implementation steps

1. **The crate.** `examples/cookbook/Cargo.toml` as
   `site/snippets/Cargo.toml` is written (workspace version, edition,
   rust-version, licence, `[lints] workspace = true`), with `shuyi` by
   path and `autoexamples = false`. `src/main.rs` holds the table and the
   crate doc pointing at the README, and no code a recipe uses, so each
   recipe reads alone. `files/` with `en.ron`, `keymap.ron`,
   `palette.ron` and a font, copied from `site/snippets/files/`.
2. **The index test** (`src/index.rs`), as the Scope lists, reading
   `examples/` and `README.md` from `env!("CARGO_MANIFEST_DIR")`, and the
   program's table. Write it first, so each recipe is checked as it
   lands.
3. **Pictures:** `draw_a_picture`, `move_a_picture` and
   `animate_a_picture`. Then **screens and text** (each in `examples/<task>.rs`, with its row):
   `hello_screen` (a screen that prints a line, `print_centered`),
   `text_from_files` (player text by key from `en.ron`),
   `menu` (a list picked with `UiAction`), `pause_overlay` (a screen
   pushed over another with `Transition::Push`, popped with a value,
   `Screen::uncovered`), `type_a_name` (`TextAsk` and the answer).
4. **Input:** `move_with_actions` (an `ActionSet` and its keymap),
   `pad_and_keys` (the same game played with `Harness::pad`),
   `pointer_click` (`crates/ui/src/input/pointer.rs`), `drop_a_file`
   (`DroppedFile`, `Harness::drop_file`), `rebind_keys` (the player's
   keymap changed and saved).
5. **Sound, saves and settings:** `play_sound` (`add_sound` and
   `play_sound`, tested by `Harness::sounds`), `sound_volume` (the
   player's volume in the settings), `save_and_load` (a `SaveFormat`
   type written to `Storage` and read back after `into_storage`),
   `profiles` (two profiles, each its own slot), `settings_screen` (a
   setting changed and kept).
6. **Rules and time, files and tools:** `turn_rules` (a `TurnRules`
   game: `check` and `apply`), `undo` (the history,
   `crates/core/src/history.rs`), `tick_game` (`TickSim`,
   `crates/core/src/tick.rs`), `random_from_a_seed` (`SimRng`, same seed
   same rolls), `ease_a_move` (`crates/core/src/ease.rs`),
   `find_a_path` (`crates/core/src/path.rs`), `grid_map_from_a_file`
   (`GridMap`, `crates/assets/src/grid_map.rs`), `camera_follow`
   (`crates/ui/src/grid/camera.rs`), `talk` (a `.dlg` scene played by
   `DialoguePlayer`), `a_bot_plays` (`shuyi::core::bots::play` and a
   `Bot`), `replay_a_session` (`Harness::start_recording` and
   `play_to`). Read each type's docs first: a recipe uses the API as it
   is and adds none. If one doesn't fit in 120 lines, it is two recipes
   or it is left out with a "Not yet" row.
   And four more that change the finished box pusher (`site/tutorial/10-ship`),
   for the wishes its last page has no worked answer to:
   `second_kind_of_piece` (a new map feature, its rule and its look),
   `foe_takes_a_turn` (a piece the rules move after the player),
   `reset_the_level` (a new action that starts a new `History`) and
   `move_limit` (a level lost after a number of moves). Each stands alone
   in its file, with the same names the box pusher uses.
7. **The skills.** `skills/shuyi-audio/` and `skills/shuyi-save/`, each
   modelled on `skills/shuyi-dialogue/` (frontmatter `name`,
   `description` with when to use and when not, `license`,
   `metadata.version`). Their `example.ron` runs on a game from `shuyi
   new` (`template: "blank"`), writes its files from `example/`, and
   checks with `Shuyi(args: ["run", …])` and `Cargo(args: ["test", …])`
   steps, as `skills/shuyi-debug-replay/example.ron` does. Run
   `cargo shuyi check-skills skills` and `cargo xtask skill-examples`.
   Add both to `skills/README.md`'s list. Check whether `shuyi new`
   copies a fixed list of skills (`crates/cli/src/contract/new.rs`); if
   it does, add them there.
8. **The docs map row,** as the Scope says, and the book's
   `games-and-screens.md` and `saves-and-settings.md` each end with a
   line pointing at the cookbook's recipes for their topic.
9. Write the engine lint's rule into the recipes: units spelled out in
   strings, no lone letter that reads as a key. Run `cargo xtask gates
   --fast` and the crate's clippy and tests (ADR-0166).

## Acceptance criteria

- [ ] `examples/cookbook/` is a workspace member with at least 20
      recipes in `examples/`, each at most 120 lines, each with a `//!`
      task line and a test.
- [ ] `cargo test -p cookbook` runs every recipe's test (the count of
      tests run is at least the count of recipes).
- [ ] The index test fails when a recipe has no README row, when a row
      names a missing file, when a file is 121 lines, and when a file is
      not in the program's table (a unit test of its check over a fixture
      of each case).
- [ ] The crate builds one program: `cargo test -p cookbook --no-run`
      lists one executable.
- [ ] Each idea of step 10's *Where next* links a recipe or a section.
- [ ] No recipe's game code names a key, and the engine lint (`cargo xtask gates --fast`) passes.
- [ ] No recipe's test reads cells or colours.
- [ ] `cargo run -p cookbook -- play_sound` opens a window and
      plays the sound (checked by hand once, said in the completion
      notes).
- [ ] `skills/shuyi-audio/` and `skills/shuyi-save/` pass
      `cargo shuyi check-skills skills`, and their worked examples pass
      `cargo xtask skill-examples`.
- [ ] `skills/README.md` lists both skills, and `docs/README.md` has the
      cookbook's row.
- [ ] Each either-order clause above is settled in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the index test's checks, each over a small fixture that breaks
  it once.
- Integration: one headless test per recipe, through
  `BasicGame::harness()`.
- Snapshot / integration: the two skills' worked examples in CI's
  `skills` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
