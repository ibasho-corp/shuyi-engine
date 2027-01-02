---
id: "3895"
title: A new game is tried with a 48 kHz WAV and a 22.05 kHz OGG, on the desktop and on the web
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["2272"]
nick_input: none
completed:
---

# 3895 — Try other sound rates in a new game

## Context

2272 let a sound file be at 22.05, 24, 32 or 48 kHz. Its tests load and play
such files through the in-house backend (`crates/app/src/audio/in_house/tests.rs`),
which the desktop and web builds share, but no new game was run in a window or a
browser with them.

## Nick input

None.

## Scope

**In:** make a game with `shuyi new`, replace two of its sound cues' files with a
48 kHz WAV and a 22.05 kHz OGG, and run it on the desktop and as a web export.
Each cue plays, and neither the desktop's log nor the browser's console has a
warning of it. Write how it was tried in the completion notes.

**Out (do not do):** judging how the sound is resampled (3239 measures it).

## Implementation steps

1. Make the game, make the two files and name them in `files/audio.ron`.
2. Run it on the desktop, then `cargo shuyi export web`, and play each cue.
3. A fault found is a ticket of its own, unless it is a line's fix.

## Acceptance criteria

- [ ] Both files pass `cargo shuyi lint` and play on the desktop with no warning.
- [ ] Both play in the web export with no warning in the console.

## Tests required

- None beyond the trial.

## Completion notes

*(Filled in by the session that completes the ticket.)*
