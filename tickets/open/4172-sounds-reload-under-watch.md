---
id: "4172"
title: "run --watch reloads a short-path game's sounds: a saved .sfx.ron, sound file or audio.ron is heard at its next play"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4172 — `run --watch` reloads a short-path game's sounds

## Context

Found by the audit of 2026-12-22, twice, by reading. Under `cargo shuyi
run --watch` a short-path game reloads its text, keys, palette and own
part
([ADR-0164](../../docs/adr/0164-the-short-path-reloads-its-own-files-and-restarts-on-a-new-own-part.md)).
A saved `sfx/coin.sfx.ron`, a cue's new volume or a new duck rule changes
nothing, and nothing says so. `docs/formats.md`, *Hot reload*, names the
font atlas and the picture table as read once, and not the sounds.

A sound can be heard outside the game (`cargo shuyi sfx <file> --wav`).
What is missing is hearing it in its place, at its volume, over the rest:
today that is a restart and the walk back. No factor is claimed: the
saving is one restart per change.

The manifest is read once and copied in five places:

- `BasicData::load` reads `audio.ron` outside `recorded`
  (`crates/ui/src/basic.rs:215`), and `reload` never reads it again;
- `Ctx::new` tells the queue the cues (`ctx.rs:666`) and builds the sound
  groups (`:667`);
- `Game::with_stack` takes the default music switch and the duck rules
  (`game.rs:386-389`), in private fields;
- `Backend::start` hands `Player::load` a clone
  (`crates/app/src/backend.rs:235`), which decodes every sound once
  (`crates/platform/src/audio/player.rs:571-611`).

The cue rules and `Ctx::pick_music` read the live manifest each frame
(`crates/platform/src/app.rs:1857`), so they follow by themselves.
`Player` is behind the `Platform` trait and keeps no reader of files.

## Nick input

None.

## Scope

**In:**
- **`BasicData`**: the manifest is a fifth value that reloads, named
  `AUDIO_RON`, with the checks of the load. A failed read keeps the old
  one, and its errors show over the frame. An `audio.ron` added to a game
  that had none is read too.
- **`Game::refresh_audio`** (name to taste), called by `Game::reloaded`
  when a hook asked for it with `Ctx::refresh_audio`, as `refresh_keymap`
  works: the queue's cues, the sound groups, the gains, the duck rules and
  the default music switch are built again. A sound the game added at run
  time (`AudioQueue::add_sound`) whose cue the new manifest now has is
  removed, with a line in the log.
- **The device**: a provided method on `Audio`
  (`crates/platform/src/audio.rs`), `reload(&mut self, manifest:
  &AudioManifest, changed: &[String])`, which does nothing by default.
  `App` calls it after the game's modules when the manifest reloaded. In
  `Player`:
  - only the files that changed, and those of cues that are new, are
    decoded; a cue that is gone is dropped;
  - a copy already sounding finishes on the old sound;
  - a file that fails keeps the old sound, and is a warning;
  - the manifest and its sounds change **together**, so a variant's
    number never points past the files loaded.
- **The headless device** takes the call and lists what it was told, for
  tests.
- `docs/formats.md`, ADR-0164 §1 and §2, `BasicData::reload`'s doc, and
  the `shuyi-audio` skill if it is there.
- **Either order with 2384:** if 2384 is done, a changed music track is
  loaded anew at its next start, and the docs say that an own part
  reading `audio_of` starts the game over at a sound's change; if not,
  nothing to do (2384 does both).

**Out (do not do):**
- Voice clips, which are loaded as they are asked for.
- A game with its own `GameData`: it calls `Ctx::refresh_audio` from its
  module.
- The web and consoles, where nothing is watched.
- Sounds in the MCP session (3414 decides what its session reads anew).

**Estimated size:** about 950 lines (code 400, tests 430, docs 120).

**Split:** past 900 lines, split off the device (steps 4 and 5) into a new
ticket. What is left alone is of use: volumes, groups, ducks and the music
switch reload, and a changed sound file is a log line saying that it
needs a restart.

## Implementation steps

1. **Check first**, on one changed `.sfx.ron`: that the bundle
   `installed_sound` reads (`crates/app/src/lib.rs:1071`) gives the new
   bytes after the poller put them in the watched layer. If it doesn't,
   the design changes: say so in the ticket before going on.
2. `BasicData`: record, reload, tests.
3. `Ctx::refresh_audio` and the game's half, with Harness tests of a
   volume, a group, a duck rule and the music switch.
4. `Audio::reload`, the player's half over the fake backend, and the
   reader of files the player then has to keep.
5. `load_sound` is async. Where files are watched it is a native backend,
   which answers at once: check that, and poll the load over frames
   rather than block if one doesn't.
6. The docs and the ADR's amendment.

## Acceptance criteria

- [ ] In the Harness, a changed cue volume is the volume of the next play,
      and a changed duck rule lowers its group by the new amount.
- [ ] Over the fake backend, a changed `sfx/a.sfx.ron` is decoded once,
      no other file is, and the next play of its cue is the new sound.
- [ ] A cue added to `audio.ron` plays; a cue taken out plays nothing, and
      a copy of it already sounding finishes.
- [ ] A broken `.sfx.ron` keeps the old sound; its error is over the frame
      with its file and line, and a good save takes it away.
- [ ] A cue whose files go from three to one while a play is on its way
      never asks for a file that isn't there.
- [ ] A build with debug tools off never calls `Audio::reload`.
- [ ] By hand: a coin's pitch changed under `run --watch` is heard at its
      next play; the completion notes say how long after the save.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `BasicData::reload` of the manifest, good, broken and added; the
  game's refresh; an added sound whose cue the manifest gains.
- Unit (`player.rs`, the fake backend): changed, added, removed and failed
  files; a playing copy.
- Integration: `crates/platform/tests/it/basic_reload.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
