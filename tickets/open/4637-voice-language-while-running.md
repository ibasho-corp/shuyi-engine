---
id: "4637"
title: "The voice clips' language is the player's: chosen from the settings, and changed while the game runs"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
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
  (`pt-BR`, then `pt`: `Lang::chain` without its last step, the source
  language). A line is never spoken in the source language unless the game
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
3. `Ctx::set_voice_manifest` called again: the voice stopped, what was
   preloaded let go.
4. The session's record and its replay.
5. `docs/platform-backends.md`, ADR-0046's line in the docs that name it,
   the audio skill and the book.

## Acceptance criteria

- [ ] With folders `en` and `fr`, changing the setting from one to the other plays the next line from the new folder, and the voice that sounded stops.
- [ ] With no folder for the language wanted, `has_voices` is false and the log has no line about it.
- [ ] `pt-BR` with only a folder `pt` plays from `pt`.
- [ ] A language with no folder is silent, though the source language has one.
- [ ] A session with a change of language replays to the same requests; a record made before this ticket still replays.
- [ ] A game that doesn't write the method behaves as before (the existing tests pass unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the choice of the folder, each case.
- Integration: a harness run with two manifests; the record and its
  replay.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
