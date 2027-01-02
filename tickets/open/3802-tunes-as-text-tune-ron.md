---
id: "3802"
title: "Tunes from text: a .tune.ron of up to four channels of notes played by .sfx.ron instruments, rendered in integers to a music track as it loads, with loop points and cargo shuyi tune"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2384", "4580"]
nick_input: none
completed:
---

# 3802 — Tunes from text

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [8:20], [10:28] and [41:24]: he asked for three songs in the first prompt. We make tunes from text, not songs with voices.

- Up to 6 channels, in the title and the scope. `Instrument` gains `to_percent`: the pitch slides there over the note, which makes a kick drum.
- **No new command and no new MCP tool.** Strike the `cargo shuyi tune` bullet and step 6. `import x.tune.ron` answers length, peak and each channel's range, level and first row, with two warnings: a channel 20 dB under the mix, and two channels on the same notes for over half their rows. Then and `cargo shuyi sfx level:theme` writes a preset tune and its cue, through 4580's code.
- Two presets, `title` and `level`, move here from 3827, which strikes them.
- The skill says what this is: a placeholder until there is a recorded or generated song. Write three short tunes and let the person choose; choosing among five took him minutes, and mending one took 29 and failed.
- The mix's loudest 50 ms is a level of 6,000, under 4580's effects.

**Done when**, besides the criteria below: a looping 60-second tune is in a new game in 1 call, with no click at its seam. **Guard:** the golden row.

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

**What a render costs.** ADR-0144 renders a sound effect at load because
it is short. A tune of 3 minutes and 4 channels is 180 × 44,100 × 4 =
31.8 million samples, against 22,050 for a half-second effect: 1,440
times the work. `sfx::render` (`crates/assets/src/sfx.rs`) works out the
phase step for each sample, with a 128-bit division, even when the pitch
doesn't change. 64 bits are enough: a pitch is at most `MAX_PITCH`,
5,120,000, which shifted by 32 is under 2^55. The time isn't measured.
The samples of 3 minutes are 15.9 MB (mono, 16 bits), and the WAV made
from them is as much again while both are held.

**Where it can run.** The in-house backend's `load_music`
(`crates/app/src/audio/in_house.rs`) reads a track on a thread of its own
natively (`Pending::spawn`), and in a coroutine on the web, which has no
thread. A render in the file hook would hold the game's thread instead.

**Loop points.** Nothing in the engine reads a WAV's `smpl` chunk today
(`grep smpl` over `crates/`): `Track::new` in `in_house.rs` takes a loop
region from an Ogg file's tags alone.

Amended 2026-12-22 (audit): the presets moved to 3827, and a tune is rendered inside the backend's music load through a cheaper kernel, with its time and memory measured.

## Nick input

None. (Q5 confirms that this ticket is not parked MIDI work. If Nick says it is, park this ticket with 2205.)

## Scope

**In:**
- An ADR: `.tune.ron` as the `tune` feature of `shuyi-assets`, off by default (rule 13). It covers rendering at load, integers, why it is not ADR-0014's sequence, and the names (ours).
- **A kernel under `sfx::render`:** a function that writes a run of samples, with the phase step in 64 bits, worked out once while the pitch is constant and for each sample only under a slide or a vibrato. `sfx::render` calls it, and the rows of `crates/assets/tests/golden/sfx.ron` don't change. A tune calls the kernel, not `sfx::render`, which cuts a sound at `sfx::MAX_MS` (5 s): a held note may be longer.
- `shuyi_assets::tune` (`crates/assets/src/tune.rs`, behind `tune`, which turns on `sfx`; `no_std` + `alloc`, no float):
  - `TuneDef` (kind `"tune"`), `deny_unknown_fields`, `#[non_exhaustive]`:
    - `bpm: u16` (40–300) and `rows_per_beat: u8` (1–8);
    - `instruments: BTreeMap<String, Instrument>`. An `Instrument` is an `SfxDef`'s `wave`, envelope, `volume` and `vibrato`, without its pitch: a note gives the pitch;
    - `patterns: BTreeMap<String, Pattern>`. A `Pattern` is up to 4 channels, each a string of cells separated by spaces. A cell is a note (`C4`, `F#3`, `Bb5`), `.` (the last note goes on), `-` (silence) or `~` (slide to the next note). An instrument name per channel, and an optional volume per channel;
    - `order: Vec<String>` (patterns in play order) and `loop_from: Option<usize>` (the order index the track loops back to).
  - `tune::from_source` with every problem at its line and column: an unknown note, a channel of a different length from the others, a missing instrument, `loop_from` past the order.
  - `tune::render(&TuneDef) -> Rendered { samples: Vec<i16>, loop_sample: Option<u64> }`. It is mono at `audio::SAMPLE_RATE`, each note rendered by the kernel's waves and envelope at the note's equal-tempered pitch from an integer table (A4 = 440 Hz, in 1/256 Hz), and channels summed with saturation. At most 3 minutes (`MAX_MS`). It is a `Rendering` run to its end: a value that renders a bounded number of frames a call, for the web.
  - A tune's length comes from its definition (rows × the length of a row), never from a render: the manifest's check and the music clock ask for it.
  - `tune::to_wav` writes the loop point as a WAV `smpl` chunk. `MusicTrack` reads it, and so does the in-house backend's `Track::new`, as a WAV's `file_region`.
- **Formats**, under `#[cfg(feature = "tune")]`: `TuneDefRon` (with `Encode`) and `TuneRon` for the `MusicTrack` kind (a name ending `.tune.ron`). A golden row `music track: tune` hashes the samples of three small tunes in the tests' fixtures.
- `audio::playable_music(name, bytes)`: a `.tune.ron` becomes its WAV, anything else is unchanged. The in-house backend's `load_music` calls it on the bytes it read, inside the thread it already starts. On the web its coroutine runs a `Rendering` one slice a frame. The music folder a game's `Files` read gives a `.tune.ron` as it is, never rendered. The Playdate's audio bake (`crates/cli/src/export/playdate/audio.rs`) calls it on each track it reads there.
- **Either order with 2384:** if 2384 is done, add a `.tune.ron` cue to its test bundle, with the music clock running; if not, 2384 adds that cue. Its music folder needs no call either way.
- **`cargo shuyi tune <file> [--out <file.tune.ron>] [--wav <file.wav>]`** and an MCP op `tune`, over files. Like `sfx`, the answer has the text, the length, the peak, the loop sample and, per channel, its note range and how many notes it plays. An agent that can't hear still checks numbers.
- **Either order with 2779:** if 2779 is done, its tune is a committed `files/music/clip.ogg`: leave it; if not, nothing to do (2779 writes its tune as a `.tune.ron`).
- **Either order with 3836:** if 3836 is done, add the tune kind to its list of every `Bakeable` engine kind and to the binary-form snapshot; if not, nothing to do (3836 lists every kind there is when it lands).

**Out (do not do):**
- Presets, their list, and naming one in the command and the op (3827 does it).
- MIDI, sound banks, playing notes live, a beat clock (2205, 2206, 2365: parked).
- Effects beyond vibrato and slide (3238's buses).
- Streaming a tune as it plays (2295).
- Model-made music (Q1).

**Estimated size:** about 1,200 lines (code 650, tests 400, docs 150).

**Split:** past 1,100 lines, split off `cargo shuyi tune` and its MCP op (step 6) into a new ticket, which 3827 then waits on too.

## Implementation steps

1. Read `sfx.rs` (`render`, `Wave`, the envelope), `audio.rs` (`playable`, `SAMPLE_RATE`), `audio/formats.rs` (`MusicTrack`), `load_music` and `Track::new` in `crates/app/src/audio/in_house.rs`, `contract/sfx.rs`, ADR-0144 and ADR-0014.
2. The kernel under `sfx::render`, with the `sfx` golden rows unchanged.
3. `tune.rs`: the types, the cell parser with columns, `from_source`.
4. `Rendering` and `render`: the pitch table, notes through the kernel, mixing, the loop point; `to_wav` with `smpl`. Measure a tune of 3 minutes and 4 channels, in a native release build and on wasm32. The aim is 200 ms and 500 ms. If it is missed, keep the samples of each distinct note and mix them again where it comes back; the key holds all they depend on (the instrument, the pitch, the length, the volume, a slide's target, a noise's seed). Don't keep whole patterns: `.` and `~` cross from one to the next. If it is still missed, the notes give the numbers.
5. The formats, the registry test, the golden row, `playable_music` and the backend's two loads, `Track::new`'s `smpl`, `docs/formats.md`.
6. The CLI and the op.
7. The ADR; `skills/shuyi-cinematic` and the cookbook's music recipe (**either order with 2786:** if 2786 is done, add a `tune` recipe to `examples/cookbook/`; if not, nothing to do, as 2786 writes recipes from what exists); the book.

## Acceptance criteria

- [ ] A one-channel tune of `A4` at 60 bpm, 1 row per beat, with a square instrument, renders one second whose zero crossings come every 50 samples ± 1 (a 440 Hz square at 44 100).
- [ ] Two channels of the same note at full volume saturate, not wrap (no sample changes sign against the one-channel render).
- [ ] `loop_from: Some(1)` puts `loop_sample` at the first sample of the second pattern, `MusicTrack` reads it back, and the in-house backend goes round from it.
- [ ] The rows of `crates/assets/tests/golden/sfx.ron` are unchanged.
- [ ] The completion notes give the render's time for a 3-minute, 4-channel tune, native release and wasm32, and the peak memory of its load.
- [ ] `load_music` of a `.tune.ron` returns before the render is done natively; on the web no poll renders more than one slice (tests).
- [ ] A cell `H4` and a channel one cell short give errors with their line and column, in one call.
- [ ] The golden row is equal on native and wasm32.
- [ ] The MCP `tune` answer gives the length, the peak and each channel's range.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cell parser, the pitch table, mixing, the loop.
- Property: a tune rendered in slices of any size gives `render`'s samples; its length equals rows × the length of a row.
- Snapshot / integration: the golden row; the op's answer; a Harness run of a short-path game whose music cue is a `.tune.ron` (if 2384 is done).

## Completion notes
