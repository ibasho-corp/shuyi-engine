---
id: "4637"
title: "The voice clips' language is the player's: chosen from the settings, and changed while the game runs"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 4637 — The voice clips' language is the player's: chosen from the settings, and changed while the game runs

## Context

A request from a game on the engine.

1. **The game ticket:** game#0755. It is not a blocker of this one.
2. **The job in one sentence:** a player who switches the text to another
   language hears that language's voices, without starting the game again.
3. **No friction review:** a missing feature.
4. **The generic shape:** `VoiceFiles` (`crates/app/src/lib.rs`) holds the
   language as a `&'static str`, fixed when the game is built. `run` reads
   that one manifest once, before the first frame, and hands its text to
   the game (`Ctx::set_voice_manifest`). A game with voices in two
   languages can ship both folders and play only one.
5. **An example from another genre:** an adventure game with English and
   French voices, or a language-learning game whose player switches often.

2725 (voices of a visual novel) plans the language in use as a part of a
much larger ticket, for its own story player. This ticket does the files
alone, for any game, and 2725 stays as it is.

## Nick input

None.

## Scope

**In:**
- **The game says which language's voices it wants:** a provided method on
  `GameData`, `voice_lang` (working name), given the settings and the
  language the text is shown in. `None`, the default, is
  `VoiceFiles::lang`, so a game of today behaves as before. A game may
  follow the text, or offer the voices apart from it.
- **The backend reads that language's folder** at start and each time the
  answer changes: the manifest again, and clips from the new folder. The
  voice that plays is stopped, and clips loaded ahead are let go.
- With no folder for a language the game named, the wider one is tried
  (`pt-BR`, then `pt`: the tag's own parents, `LangCode::parent`, but never
  the source language). A line is never spoken in the source language unless the game
  names it.
- **No folder, no voices,** and nothing is said about it.
- On the web the manifest is fetched while the game runs, and lines are
  silent until it is there.
- **A session's record** keeps each manifest used, with the frame it came
  in, so a replay hears the same voices. An old record still loads.
- **Either order with 2725:** if 2725 is done, its lookup of a line's clip
  goes through this language and this manifest; if not, nothing to do
  (2725 uses this reading when it is worked).
- Additive: a provided method. No dependency. The game's PR that moves the
  pin follows this one.

**Out (do not do):**
- A row in the options for the voices' language: a game adds one.
- Whether a clip still fits a reworded line: the game's `GameData::voices`
  decides that, as now, with the new language's lines.
- The Playdate, which ships one language: 3078.
- Mouths, blinking and the rest of 2725.

**Estimated size:** about 700 lines (code 280, tests 320, docs 100).

## Implementation steps

1. The method, and a pure function from the language wanted, its chain and
   the folders there to the folder to read.
2. The backend: ask each frame, read on a change, on native and the web.
3. `Ctx::replace_voice_manifest`, through `App::set_voice_manifest`: the
   voice stopped, what was preloaded let go.
4. The session's record and its replay.
5. `docs/platform-backends.md`, ADR-0046's line in the docs that name it,
   the audio skill and the book.

## Acceptance criteria

- [x] With folders `en` and `fr`, changing the setting from one to the other plays the next line from the new folder, and the voice that sounded stops.
- [x] With no folder for the language wanted, `has_voices` is false and the log has no line about it.
- [x] `pt-BR` with only a folder `pt` plays from `pt`.
- [x] A language with no folder is silent, though the source language has one.
- [x] A session with a change of language replays to the same requests; a record made before this ticket still replays.
- [x] A game that doesn't write the method behaves as before (the existing tests pass unchanged).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): it adds none.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the choice of the folder, each case.
- Integration: a harness run with two manifests; the record and its
  replay.

## Completion notes

- **The game's side:** `GameData::voice_lang(&settings, &shown)`, `None` by
  default. `Ctx::voice_lang` gives the answer now, and
  `Ctx::replace_voice_manifest` stops the voice and lets the clips loaded
  ahead go before it takes another language's manifest.
- **The backend's side:** `App::set_voice_manifest`, between frames as
  `App::set_pacing` is; the next frame that runs the game hands it over.
  `Player::set_voice_dir` (and `PlayerDevice`'s) moves the shared player to
  another folder. `shuyi-app`'s `voice_folder.rs` asks after each frame,
  tries the folders and reads the manifest; on the web, where the file is
  fetched, lines are silent until it is there. The start without a window
  (`SHUYI_START_CHECK`) does the same.
- **The record:** `FrameRecord::voice_manifest`, optional, an empty text for
  no voices; the record's format version stays 1, so old records load.
- **Tests:** `Harness::set_voice_manifest`.

Deviations:

- The wider languages are the tag's parents, not `Lang::chain`: the chain
  keeps only languages with a text pack, so `pt-BR` text with no `pt` pack
  would never have found the voices of `pt`.
- `Ctx::set_voice_manifest` called again still asks for nothing, as an
  existing test holds; the new `replace_voice_manifest` stops the voice.
- A game that names a language gets its first manifest once it has loaded,
  before its first frame, and not in its `Setup`: which language it wants is
  known only then. `Setup::ctx` leaves the setup's manifest out for it, so it
  never speaks a line in the wrong language first.
- A folder counts as there when its manifest is: the web can ask for
  nothing else. A manifest that is there and can't be read is a warning, as
  before, and no wider language is tried.

Not checked by hand: the web build in a browser. A test holds the wait with a
manifest that takes frames to come.

Searched the game's code for `voice_manifest` and `VoiceFiles`: it calls
`set_voice_manifest` and `VoiceFiles::new`, which behave as before.

Game: game#0755

Follow-ups: none (3078 and 2725, both open, say what they take from this one)

Coordinated: 4132, 4162, 4627, 4632, 4640 and 3852 (each changes other parts of
files this ticket changes; no shared piece, the second to land merges)
Coordinated: 4628 told, no answer
