---
id: "4406"
title: "The page for people from Godot and Unity has the words they look for first, and says plainly what Shuyi lacks"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4406 — The page for people from another engine has their words and our gaps

## Context

From the audit of 2026-12-22. Appendix A,
`site/content/learn/book/from-another-engine.md`, draws its table from the
19 `[[term]]` rows of `site/data/engine-terms.toml` (3413, done).

- **The first words are missing.** No row names a sprite, a sound, a tile
  map, a camera, a timer, an animation clip, a picture or a menu. Four of
  them are in the same file as `[[guess]]` aliases for rustdoc only
  (`draw_sprite`, `TileMap`, `Camera2D`, `Timer`), and so is `Texture2D`
  for a picture. The page never shows a guess.
- **The gaps are hidden.** The page says "'none yet' means Shuyi has no
  counterpart today" (line 24), and one row says it (a prefab). So a reader
  takes collision, physics, a camera that follows smoothly, particles,
  shaders and an editor to be somewhere. None is built: each is an open or
  a parked ticket (1122, 1128, 1120, 2103, 2327, 2506).
- **One heading claims too much.** *What has no counterpart elsewhere*
  (line 29) stands over a sentence that says "rarer", and the page's own
  table gives other engines' test tools beside the Harness. The project's
  rule is never to assume it is ahead of other engines.
- **Chapter 6 names a module that isn't there.** "a feature of `shuyi`,
  such as physics or online play" (`games-and-screens.md:465`):
  `docs/modules.ron` has rigid-body physics as `parked`.

## Nick input

None.

## Scope

**In:**
- **Rows for what there is**, each with its chapter's link:

  | Shuyi's | Path of the row's first item |
  | ------- | ---------------------------- |
  | a sprite | `shuyi_ui::frame::glyph_buffer::GlyphBuffer::add_sprite` |
  | a sound cue, `ctx.audio.play_sound` | `shuyi_ui::audio::AudioQueue::play_sound` |
  | a picture of the image table | `shuyi_assets::image::Image` |
  | a grid map | `shuyi_assets::grid_map::GridMap` |
  | the grid kit's camera, by whole tiles | `shuyi_ui::grid::camera::Camera` |
  | a timer counted in steps | `shuyi_core::timer::Countdown`, and `Every` |
  | an animation clip | `shuyi_assets::anim::AnimationClip` |
  | a menu, and the engine's other widgets | `shuyi_ui::widgets::menu::Menu` |

  The guesses on those items move into the row's `aliases` and leave the
  `[[guess]]` list: the aliases on the items stay as they are.
- **"None yet" rows**, each with its open ticket: collision and movers
  (1122), rigid-body physics (1128), a camera that follows smoothly (1120),
  particles (2103), a game's own shaders (2327), a visual editor (2506).
  2506 is parked research, so its row promises nothing.
- **The page:** the heading becomes *Ideas to read about first*. No sentence
  says an idea is Shuyi's alone.
- **Chapter 6** names a module that `docs/modules.ron` has as `ready` in
  place of physics.

**Out (do not do):**
- Building any of the six.
- An ECS's rows: 2108 adds them. The stats' row: 2142.
- New doc aliases on engine items. If a row needs one, it is a line in that
  crate, and the notes say which.
- The names agents guess: 3439.

## Implementation steps

1. Write the other engines' words from their own current docs, not from
   memory: each cell is one word a reader would type. Write "—" where an
   engine has none.
2. The rows, in the order a newcomer asks: what is seen, what is heard, what
   moves, then the gaps together at the end.
3. The page and chapter 6.
4. `cargo xtask api-text --check` (CI's `api` job) holds each path, alias
   and ticket. It fails a "none yet" row whose ticket is done, so a gap
   can't stay listed once it is filled.

## Acceptance criteria

- [ ] The table has a row for a sprite, a sound, a picture, a tile map, a
      camera, a timer, an animation clip and a menu, and a "none yet" row
      for each of the six gaps.
- [ ] No name is both in a row's `aliases` and a `[[guess]]`.
- [ ] `git grep -i "no counterpart elsewhere" -- site` finds nothing.
- [ ] **Guard:** a test of `api_text.rs` fails when one of the common words
      (sprite, sound, tile map, camera, collision, physics, particles,
      shader, editor) is in no row's text. It is one short list, there so
      that the next edit of the table can't drop a gap silently.
- [ ] `cargo xtask api-text --check` and `cargo xtask llms --check` pass.
- [ ] The book's chapter is updated (2802): this ticket is that change.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard over the real file, and over a fixture that lacks a word.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
