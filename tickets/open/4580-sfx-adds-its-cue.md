---
id: "4580"
title: "shuyi sfx --cue puts a sound into the game in one call: the file written, its cue added to audio.ron, and the line that plays it answered"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/sfx.rs", "crates/cli/src/contract/dispatch.rs", "crates/cli/src/mcp.rs", "docs/contract.md", "skills/shuyi-new-game/SKILL.md"]
---

# 4580 — shuyi sfx --cue puts a sound into the game in one call

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [8:43] (a noise for everything he touches) and [22:00], [58:38] (the sound blasts him, twice).

- Strike `cue`, `variants` and "Volume 80". `SfxInput` gains `cues: Vec<String>`, each `preset:id` or `preset:id:variants`: `cargo shuyi sfx coin:eat hit:bump:3 explosion:burst`.
- All or nothing: make every text, check the new `audio.ron`, then write every file or none.
- **One loudness:** each cue's `volume` is set so its loudest 50 ms, times the volume, is its preset's level of 32,767: 4,000 for `tick` and `blip`, 10,000 for `explosion`, 8,000 for the rest (first values). One level for all would make a tick as loud as a blast, and `tick`, `laser` and `blip` can't reach 8,000 as they are (measured 3,954, 5,690 and 7,177). When 100 isn't enough, raise the `.sfx.ron`'s own `volume` first.
- **No two games with the same coin:** with `cues` and no seed, the seed comes from the game's id and the cue's id, and is written in the file. Today every game gets seed 0.
- The answer gives each cue's line of code.
- `skills/shuyi-new-game/SKILL.md`, *Sounds*: this one call in place of the two commands.

- The skill says: variants keep a repeated sound from grating; to choose between sounds, take different presets.

**Done when**, besides the criteria below: eight sounds take 1 call, not about 24; every preset lands within 5 % of its level; `coin:eat` differs between two games and is equal twice in one. **Guard:** a test that runs that line on a new game and then `check`.

## Context

Found twice by the audit of 2026-12-22, by reading the contract and the
skill. `shuyi sfx coin --out crates/game/files/sfx/coin.sfx.ron`
(`crates/cli/src/contract/sfx.rs`, ADR-0144) writes the sound and stops.
The *Sounds* section of `skills/shuyi-new-game/SKILL.md` then has the
agent add the cue by hand:

```ron
(id: "coin", files: ["sfx/coin.sfx.ron"], volume: 80, credit: Own),
```

So a new sound is three calls: `sfx`, a `patch` (`add` at `/sounds/-`) and
a `check`. Between the first and the second it is a file that nothing
plays, and no check reports it. The path has two forms: `--out` is from
the working folder, the cue's from the game's files folder, and the agent
converts one to the other by hand. Several variants of one sound, which
the cue rules are made for (`pick: NoRepeat`) and a preset's `seed` gives,
are a call each.

The gain is small and certain: three calls become one for each sound, and
the two mistakes (a wrong path, a file never cued) can't be made.

## Nick input

None.

## Scope

**In:**
- `SfxInput` gains `cue: Option<String>` (the cue's id) and
  `variants: Option<u8>` (1 unless given, at most 8; only with `cue` and a
  preset). On the command line: `sfx coin --cue coin [--variants 3]`.
- With `cue`:
  - the project is the one the working folder is in, or `project` over MCP
    (`takes_project` gains `Op::Sfx`); without a project, `SH1001`;
  - `out` is `sfx/<cue>.sfx.ron` in the project's files folder
    (`shuyi.ron`'s `assets`, `assets` unless it says) unless given. An
    `out` outside that folder is refused. Variants are
    `sfx/<cue>_1.sfx.ron` and so on, with seeds `seed`, `seed + 1` …;
  - the cue is added at the end of `audio.ron`'s `sounds`, with
    `ron_text::apply`, so the file's comments and layout stay. Volume 80,
    `credit: Own`, and `pick: NoRepeat` when there are variants;
  - the new text of `audio.ron` must read as an audio manifest
    (`Importers::standard`), the new sounds being found, before anything
    is written. An id that is there already is refused. A refusal writes
    no file at all;
  - the answer adds the cue's id and the line that plays it
    (`ctx.audio.play_sound("coin")`), and lists every file written.
- **Either order with 4546** (one patch writes several files, all or none):
  if 4546 is done, the new sounds and `audio.ron` go through its plan and
  commit; if not, write them here, and 4546 moves them onto it.
- The skill's *Sounds* section uses it, and keeps the by-hand form for a
  WAV or an OGG.

**Out (do not do):**
- Running the game's `check` after the write (4064 does it, for every
  operation that writes, this one with its two files included).
- Changing or removing a cue that is there: `patch` does it.
- A volume, group or priority option: edit the cue.
- Music cues.
- A game that builds its manifest in code or keeps no `audio.ron` in its
  files folder: refuse, and say to write the sound with `out` alone.

Without `cue`, nothing changes: no project is needed, and the answer is
the one of today.

The MCP tool list is at 155,412 of its 155,648 bytes
(`TOOLS_LIST_BUDGET`, `crates/cli/src/mcp.rs`), which only goes down. Two
fields, `project` and the answer's `cue` won't fit in 236 bytes: shorten
`sfx`'s own descriptions to pay for them, and say the size before and
after in the notes. If they can't be paid for, drop `variants` first.

## Implementation steps

1. `project.rs`: one function for a project's files folder. `watch.rs`
   holds the default today (`DEFAULT_ASSETS`).
2. `sfx.rs`: the fields, `parse_args`, the usage. Make every text first
   (each variant's, the manifest's), check them, then write.
3. `dispatch.rs` and `contract/cli.rs`: hand `sfx` the project when there
   is one, never require it without `cue`.
4. `mcp.rs` (`takes_project`, the description) and `mcp/outputs.rs`: class
   the new fields. `cue` becomes part of a path, so it takes the letters,
   digits, `_` and `-` only.
5. Schemas, `docs/contract.md`, the skill, the book.

## Acceptance criteria

- [ ] On a new blank game, `sfx coin --cue coin` is followed by a passing
      `check`, and a Harness test that plays `coin` records it.
- [ ] `sfx hit --cue hurt --variants 3` writes three files that differ and
      one cue naming them with `pick: NoRepeat`.
- [ ] The comments at the top of the template's `audio.ron` are still
      there, byte for byte.
- [ ] A second run with the same id is refused with `SH0001`, and every
      file is byte-equal.
- [ ] An `audio.ron` that doesn't read is refused, and no sound file is
      written.
- [ ] `sfx coin --out c.sfx.ron` outside a project answers as today.
- [ ] The tool list is within `TOOLS_LIST_BUDGET`, unchanged or lower.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the arguments; the refusals, each with nothing written; the
  default path with `assets` set and not set.
- Integration: the template game above, on the command line and over MCP
  with `project`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
