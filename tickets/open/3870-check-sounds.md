---
id: "3870"
title: "shuyi check --sounds measures every cue of a game and names the silent, clipped, late, unbalanced and badly looping ones"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/check.rs", "crates/cli/src/export/playdate/audio.rs", "crates/cli/errors", "crates/platform/src/audio", "crates/app/src/audio/in_house.rs", "docs/contract.md", "skills/shuyi-new-game/SKILL.md"]
---

# 3870 — shuyi check --sounds measures every cue of a game

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). After 4580. Strike "whether two cues sound alike" from *Out*, and add a warning `alike`: two cues whose length, zero crossings a second and level are each within 10 %.

## Context

Found by the audit of 2026-12-22, by reading the code. An agent can look
at a game's pictures (`frame_png`). It can't hear, and the engine gives it almost no numbers for sound:

- `sfx` answers a sound's length, samples and loudest sample, for one
  `.sfx.ron`. Its `--wav` is for a person to listen to.
- The manifest's check (`Check::sound` and `Check::music`,
  `crates/assets/src/audio.rs`) reads each file's format, rate and length,
  never its level.
- The ship bar's `audio` part (`crates/cli/src/contract/verify/ship.rs`)
  asks for one music cue and one sound cue in `audio.ron`.

So a cue that is silence, a clipped recording, a hit whose sound starts
80 ms late, or an explosion at a tenth of the loudness of a footstep
passes every check, and no open ticket measures it.

The player also has a limit no check names. The in-house backend holds
`SOUNDS` = 1,024 decoded sounds, variants each counting
(`crates/app/src/audio/in_house.rs:58`). `Player::load` goes through the
cues in id order and leaves the rest out with a log warning
(`crates/platform/src/audio/player.rs:580-592`), so the cues whose ids
sort last are silent.

Amended 2026-12-22 (audit): plain `check` also reports a manifest that
names more sound files than the player holds.

## Nick input

None.

## Scope

**In:**
- `check --sounds` (`CheckInput::sounds`, `false` unless given) decodes
  every file of `audio.ron`'s sounds and music from the game's bundle and
  answers one row a cue file in a new `CheckOutput` field `sounds`: the
  cue, the file, its length, its loudest sample (`peak`), the level of its
  loudest 50 ms (`level`, the root mean square times the cue's `volume`,
  0 to 32,767), and the silence before its first sound.
- **Problems, each with a code of its own:**

  | What | When | Kind |
  | ---- | ---- | ---- |
  | silent | no sample over 32 of 32,767 | error |
  | clipped | at least 8 runs of 3 or more samples in a row at full scale; never for a `.sfx.ron`, whose square wave is flat by design | warning |
  | late | over 30 ms before the first sample that reaches 1/16 of the peak; not for music or a looped cue | warning |
  | uneven | `level` 10 times under or over the median of its group's cues (20 dB), in a group of 4 or more | warning |
  | seam | a looped music track whose step from the loop's last sample to its first is over twice the largest step within 10 ms of either end | warning |

  The numbers are named constants, listed in `docs/contract.md`.
- A file that can't be read or decoded is a limit that names it, not a
  silent pass. So is a music track that isn't in the bundle.
- **Too many sound files**, an error with a code of its own that plain
  `check` reports, not only `--sounds`: a manifest naming more sound files
  than the player holds. Move the number to `shuyi_platform::audio`, since
  `shuyi-cli` doesn't depend on `shuyi-app`, and have both read it. The
  message names the count, the limit and the first cue that would be
  silent. Raising the limit waits for a game near it.
- Measuring is in integers, so an answer is the same on every machine.
- The skill's *Sounds* section says to run it once a game has its sounds,
  and what to change for each problem.

**Out (do not do):**
- Judging whether a sound fits, and whether two cues sound alike.
- A picture of the sounds (waveform, spectrum). The numbers carry most of
  the use. If the trial in step 5 finds a fault that they miss and a
  picture would show, file it as a follow-up with that example.
- Loudness to a broadcast standard, and any change to a file.
- A silent cue that a run plays (4065 does it), and which cues a play
  reached (4081 does it).
- Accepting more sample rates (2272 does it).
- Running it in plain `check` or in `verify`: it decodes every track.

**Estimated size:** about 980 lines (code 430, tests 400, docs 150).

**Split:** past 1,000 lines, split off the check of the sound files' count
into a new ticket.

## Implementation steps

1. Move `decode_ogg`, `decode_wav`, `float_to_i16` and `mono` from
   `crates/cli/src/export/playdate/audio.rs` to a module of `shuyi-cli`
   that both use, which gives the samples with their rate. The Playdate's
   `decode` keeps its own rule on the rate. FLAC, MP3 and `.sfx.ron` go
   through `shuyi_assets::audio::decode_to_wav`, as there.
2. A module with the measures and the five rules over `&[i16]` and a rate,
   with no file and no game in it. Compare squares in `u64`, no floats.
   Give the all-zero test a name another tool can call.
3. `check.rs`: read the manifest and its files from `game.bake(None)`'s
   bundle, as `ship.rs`'s `audio` does. Without `audio.ron` there, or
   without tools, answer a limit. Check first how a cue's `volume` becomes
   a gain in `shuyi_ui::audio`, and use the same arithmetic.
4. The codes and their pages, the flag, the text form (one line a cue,
   the loudest first), the schema, `docs/contract.md`. Move `SOUNDS` to
   `shuyi_platform::audio` and add the count to plain `check`.
5. **Try it before you settle the numbers:** run it on every example and
   template that has an `audio.ron`, and on the engine's sfx presets, and
   put the table in the notes. A rule that fires on a sound with nothing
   wrong gets its number changed or is dropped, saying why.

The MCP tool list is at 155,412 of its 155,648 bytes
(`TOOLS_LIST_BUDGET`, `crates/cli/src/mcp.rs`), which only goes down: a
flag of `check` costs less than a new tool, and what it does cost is paid
by shortening other text of `check`.

## Acceptance criteria

- [ ] One fixture for each problem reports that problem and no other, and
      the same sound without the fault reports none.
- [ ] A `.sfx.ron` square wave at volume 100 isn't clipped.
- [ ] No template, example or engine preset has an error, and each
      warning left on one is explained in the notes.
- [ ] A stereo OGG, a 32-bit float WAV, a FLAC and an MP3 are measured.
- [ ] Two runs give equal answers, on Linux and on Windows.
- [ ] Plain `check` decodes no sound file, and answers as before but for
      the count of sound files.
- [ ] A manifest naming 1,025 one-sample WAV files fails plain `check`
      with the count, the limit and the first silent cue; 1,024 pass.
- [ ] The notes give the time `check --sounds` takes on the example with
      the most music, in the build `cargo shuyi check` uses.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each rule at and past its number, on samples made in the test.
- Property: doubling every sample of an unclipped sound never makes it
  silent or late; a cue's place in the manifest never changes its row.
- Integration: `check --sounds` on the contract's fake game with one cue
  of each fault, on the command line and over MCP.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
