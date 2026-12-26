---
id: "2784"
title: "DOOM's music: its MUS lumps turned to MIDI and played through the engine's MIDI synth"
type: feature
milestone: "Engine: demos"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2780", "2206"]
nick_input: none
completed:
---

# 2784 — DOOM's music

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): MIDI moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Nick, 2026-11-03 ([`docs/decisions.md`](../../docs/decisions.md),
*Bad Apple and DOOM*). 2780 runs DOOM on the engine, from
`github.com/ibasho-corp/shuyi-doom` (GPL), with its sound effects but no
music. DOOM's music is in its WAD as **MUS** lumps (`D_*`), a compact
form of MIDI. doomgeneric converts MUS to a standard MIDI file
(`mus2mid.c`); playing it needs a MIDI synth, and the engine's is
2205 (the `shuyi-midi` module, `.mid` and `.sf2`) and 2206 (the synth,
cues that play a sequence, playback in `shuyi-app`), both parked.

Freedoom's music is its own, under its license, so the port can play it
on Pages.

## Nick input

None.

## Scope

**In** (in `ibasho-corp/shuyi-doom`, unless it says this repository):
- Each `D_*` lump converted with doomgeneric's `mus2mid` when DOOM
  starts the song, and played through 2206's sequence cues, looping
  when DOOM asks. DOOM's music volume maps to the engine's music
  volume.
- A General MIDI SoundFont under a license the port may ship (check it
  against the port's license choice, 2780), or the engine's default
  synth voices if 2206 ships them.
- Desktop and the web.
- **This repository**: the PR moves the ticket to `done/`.
- **From 2847 (done):** GPL source is never pasted into, or opened in,
  a session that edits this repository (ADR-0250 §5): the port is worked
  in sessions of its own repository, and the PR here in another.

**Out (do not do):**
- OPL (AdLib) emulation.
- Music on the Playdate: MIDI there is 3057 (parked), a follow-up once
  it's done.
- Writing a MIDI synth in the port: the engine's is 2206's.

## Implementation steps

1. Read 2205 and 2206 as done, and doomgeneric's `i_sound.c`,
   `mus2mid.c`.
2. Convert and play; the volume; the loop.
3. Play Freedoom's first map with music on the desktop and the web.

## Acceptance criteria

- [ ] Freedoom's music plays in the port on the desktop and the web,
      looping, at DOOM's music volume.
- [ ] The SoundFont's license is recorded in the port's credits.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass, here and the port's own.

## Tests required

- Unit (in the port): `mus2mid` of a hand-made MUS lump equals a known
  MIDI file.
- Snapshot / integration: the headless speaker hears the first song's
  first second equal to a golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
