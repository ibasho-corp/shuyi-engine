---
id: "3802"
title: "Tunes from text: a .tune.ron of up to four channels of notes played by .sfx.ron instruments, rendered in integers at load to a music track, with loop points, presets and cargo shuyi tune"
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

# 3802 — Tunes from text

## Context

A game an agent makes has sound effects (2225) and no music. Competitors:

- **Wanaka**, **Unity's generators** and the **Phaser Game Agent** generate music with models.
- The **PICO-8 MCP fork** (`docs/research/2924-agentic-engines.md` (Part 4, Mainstream engines), *PICO-8 / TIC-80*) authors PICO-8 music: patterns of notes on four channels played by its sfx instruments.
- **PICO-8 and TIC-80** ship a tracker. A tune is a few patterns of notes, a text form an agent can write.

What Shuyi has:

- `.sfx.ron` (2225, ADR-0144): an instrument-like sound from a few numbers, rendered in integers (`sfx::render`), and `audio::playable` (`crates/assets/src/audio.rs`), through which `run_game`'s sound hook (`installed_sound`, `crates/app/src/lib.rs`) renders a `.sfx.ron` to WAV;
- the `MusicTrack` kind (`crates/assets/src/audio/formats.rs`).
- Planned: 2384 gives short-path games a music folder; 2295 streams generated sound. MIDI with a sound bank (2205, 2206, ADR-0014) and a beat clock (2365) are **parked**.

This ticket is not MIDI. It has no `.mid` file, no sound bank, no
live synth and no float. A tune is rendered once at load, like an `.sfx.ron`.
MIDI was unparked on 2026-11-28 with the rest of tier 2, so the two can be built in either order; a tune file stays its own format, which MIDI's `Sequence` may later read.

## Nick input

None. (Q5 confirms that this ticket is not parked MIDI work. If Nick says it is, park this ticket with 2205.)

## Scope

**In:**
- An ADR: `.tune.ron` as the `tune` feature of `shuyi-assets`, off by default (rule 13). It covers rendering at load, integers, why it is not ADR-0014's sequence, and the names (ours).
- `shuyi_assets::tune` (`crates/assets/src/tune.rs`, behind `tune`, which turns on `sfx`; `no_std` + `alloc`, no float):
  - `TuneDef` (kind `"tune"`), `deny_unknown_fields`, `#[non_exhaustive]`:
    - `bpm: u16` (40–300) and `rows_per_beat: u8` (1–8);
    - `instruments: BTreeMap<String, Instrument>`. An `Instrument` is an `SfxDef`'s `wave`, envelope, `volume` and `vibrato`, without its pitch: a note gives the pitch;
    - `patterns: BTreeMap<String, Pattern>`. A `Pattern` is up to 4 channels, each a string of cells separated by spaces. A cell is a note (`C4`, `F#3`, `Bb5`), `.` (the last note goes on), `-` (silence) or `~` (slide to the next note). An instrument name per channel, and an optional volume per channel;
    - `order: Vec<String>` (patterns in play order) and `loop_from: Option<usize>` (the order index the track loops back to).
  - `tune::from_source` with every problem at its line and column: an unknown note, a channel of a different length from the others, a missing instrument, `loop_from` past the order.
  - `tune::render(&TuneDef) -> Rendered { samples: Vec<i16>, loop_sample: Option<u64> }`. It is mono at `audio::SAMPLE_RATE`, each note rendered by `sfx::render`'s waves and envelope at the note's equal-tempered pitch from an integer table (A4 = 440 Hz, in 1/256 Hz), and channels summed with saturation. At most 3 minutes (`MAX_MS`).
  - `tune::to_wav` writes the loop point as a WAV `smpl` chunk, and `MusicTrack` reads its loop.
- **Formats**, under `#[cfg(feature = "tune")]`: `TuneDefRon` (with `Encode`) and `TuneRon` for the `MusicTrack` kind (a name ending `.tune.ron`). A golden row `music track: tune` hashes three tunes' samples.
- `audio::playable_music(name, bytes)`: a `.tune.ron` becomes its WAV, anything else is unchanged. **Either order with 2384:** if 2384 is done, `basic_config`'s music folder reads through it. If not, 2384 adds the call (its amendment).
- **Presets:** six tunes as data in `crates/assets/src/tune/presets/`: `title`, `explore`, `battle`, `shop`, `victory` (a jingle, no loop) and `game_over` (no loop). `tune::PRESETS` and `tune::preset(name)`.
- **`cargo shuyi tune <file | preset> [--out <file.tune.ron>] [--wav <file.wav>]`** and an MCP op `tune`. Like `sfx`, the answer has the text, the length, the peak, the loop sample and, per channel, its note range and how many notes it plays. An agent that can't hear still checks numbers.
- **Either order with 3836:** if 3836 is done, add the tune kind to its list of every `Bakeable` engine kind and to the binary-form snapshot; if not, nothing to do (3836 lists every kind there is when it lands).

**Out (do not do):**
- MIDI, sound banks, playing notes live, a beat clock (2205, 2206, 2365: parked).
- Effects beyond vibrato and slide (3238's buses).
- Streaming a tune as it plays (2295).
- Model-made music (Q1).

**Estimated size:** about 1,400 lines (code 650, tests 400, docs and data 350).

**Split:** past 1,200 lines, split off the presets and `cargo shuyi tune`, with its MCP op (step 5), into a new ticket.

## Implementation steps

1. Read `sfx.rs` (`render`, `Wave`, the envelope), `audio.rs` (`playable`, `SAMPLE_RATE`), `audio/formats.rs` (`MusicTrack`, the WAV reader's loop handling), `contract/sfx.rs`, ADR-0144 and ADR-0014.
2. `tune.rs`: the types, the cell parser with columns, `from_source`.
3. `render`: the pitch table, notes through `sfx`'s waves, mixing, the loop point; `to_wav` with `smpl`.
4. The formats, the registry test, the golden row, `playable_music`, `docs/formats.md`.
5. Presets, the CLI and the op.
6. The ADR; `skills/shuyi-cinematic` and the cookbook's music recipe (**either order with 2786:** if 2786 is done, add a `tune` recipe to `examples/cookbook/`; if not, nothing to do, as 2786 writes recipes from what exists); the book.

## Acceptance criteria

- [ ] A one-channel tune of `A4` at 60 bpm, 1 row per beat, with a square instrument, renders one second whose zero crossings come every 50 samples ± 1 (a 440 Hz square at 44 100).
- [ ] Two channels of the same note at full volume saturate, not wrap (no sample changes sign against the one-channel render).
- [ ] `loop_from: Some(1)` puts `loop_sample` at the first sample of the second pattern, and `MusicTrack` reads it back.
- [ ] A cell `H4` and a channel one cell short give errors with their line and column, in one call.
- [ ] Each preset renders; the golden row is equal on native and wasm32.
- [ ] The MCP `tune` answer gives the length, the peak and each channel's range.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cell parser, the pitch table, mixing, the loop.
- Property: rendering is deterministic; a tune's length equals rows × the length of a row.
- Snapshot / integration: the golden row; the op's answer; a Harness run of a short-path game whose music cue is a `.tune.ron` (if 2384 is done).

## Completion notes
