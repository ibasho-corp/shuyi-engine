---
id: "4594"
title: "The ship bar reads the audio manifest a game names, and may build the web part as a release"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4594 — The ship bar reads the audio manifest a game names, and may build the web part as a release

## Context

A request from a game on the engine.

1. **The game tickets:** game#1532 and game#1533. Neither is a blocker of
   this one.
2. **The job in one sentence:** a finished game passes `shuyi verify
   --complete` when its audio file isn't called `audio.ron`, and when only
   its release build may leave the machine.
3. **No friction review:** two parts of the bar fail on a game that meets
   them.
4. **The generic shape,** in `crates/cli/src/contract/verify/ship.rs`:
   - `audio` reads one path, `shuyi_ui::basic::AUDIO_RON` (`audio.ron` at
     the root of the game's files). A game off the short path keeps its
     manifest where it likes (`base/audio.ron`) and fails with `SH2210`.
   - `web` exports with `ExportInput::default()`, a debug build. A game
     whose debug build embeds files its `disclosure` part refuses (its
     test files) can never pass, though its release passes.
5. **An example from another genre:** a visual novel with its sounds in
   `story/audio.ron`, or a puzzle game whose debug build holds its level
   editor.

## Nick input

None.

## Scope

**In:**
- `Ship` gains `audio_file: String`, `audio.ron` by default: the path of
  the audio manifest in the game's files. A path that isn't there fails
  `audio` naming both the path and the field.
- `Ship` gains `web_release: bool`, `false` by default: the `web` part is
  then exported as `shuyi export web --release` does it. A missing
  `wasm-opt` is reported with the export's own message.
- `verify --guide` prints both when they are set.
- **Either order with 4081:** if 4081 is done, its cues heard are looked
  up in the file named here; if not, nothing to do (4081 reads the named
  file).
- `docs/contract.md`, the pages `SH2210` and the web part's, and the
  `shuyi-test` and `shuyi-ship` skills.
- Additive: `Ship` reads with defaults, so every `play.ron` stays valid.
  No dependency. The game's PR that moves the pin follows this one.

**Out (do not do):**
- A bar that finds the manifest by itself.
- Making the release build the default: it needs `wasm-opt` and takes
  longer.
- Skipping the web part, or running parts one by one: 4560 does it.

## Implementation steps

1. The two fields, with their doc comments and the guide's lines.
2. `audio` reads `ship.audio_file`; `web` takes the part's flag.
3. Tests on the contract's fake game, then the docs.

## Acceptance criteria

- [ ] A fixture with its manifest at `sound/list.ron` and `audio_file` set to it passes `audio`; without the field it fails with `SH2210`.
- [ ] `audio_file` naming no file fails, and the message holds the path and `ship.audio_file`.
- [ ] With `web_release: true` the export the bar asks for is a release one (a test reads the `ExportInput`).
- [ ] A `play.ron` with neither field behaves as before (the existing tests pass unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the defaults, each field read, the export's input.
- Integration: the fixtures above through the fake game.

## Progress

- Code, tests, docs, `SH2210`/`SH2213` pages and skills committed; next: gates, completion notes, PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
