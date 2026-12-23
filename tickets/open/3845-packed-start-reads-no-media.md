---
id: "3845"
title: "A packed start reads no picture and no sound: the pack's index holds each picture's size, and the audio manifest is baked"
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

# 3845 — A packed start reads no picture and no sound: sizes in the pack's index, the audio manifest baked

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A packed short-path game's start reads every picture and sound whole:

- `ImageTable::load_with` (`crates/assets/src/image.rs:328`) calls
  `bundle.bytes(path)` for every claimed picture, to learn its size.
- `BasicData::bake` (`crates/ui/src/basic.rs:186`) bakes the English, the
  palette and the font atlas only; `BasicData::load` (`:197`) reads
  `AUDIO_RON` through the checking manifest.
- `crates/assets/src/audio.rs:1158-1172` reads every sound for
  `format_problem` and `sound_length_ms`.

**On the web** the cost is the wait, not the read. The page streams the
pack while the game runs (3318), so a load that reads every picture can't
end before nearly the whole pack has arrived. 3318 measured Hello, Grid
with a 26.2 MB pack at 25 Mbit/s: its title came at 1,467 ms, as its load
needs only the files laid first, and the pack ended at 8,401 ms. (Each
response was throttled alone; on one shared link both come later.) The
`web` profile's start-up budget is 5,000 ms, and ADR-0128 §6 says a pack
over about 12 MB can't wait for its end. No short-path game was measured.
`BasicGame::start` uses `Start::new` today and doesn't wait for its pack
at all (`crates/platform/src/basic.rs:465`).

**On the Playdate** the pack is to be read file by file from a slow disk
(3315). A game that bakes its pictures as one-bit files
(`Bake::under_as("", OneBitFile)`) has their sizes checked against the
whole file (`Bitmap::parse`).

**On desktop** it is small: the embedded image table took 2.81 ms for
2,416 pictures. The packed path is not measured.

**Why the index.** Reading the first bytes of each picture (this ticket's
first plan) leaves the reads spread through the pack, needs a whole read
for a compressed entry, and skips the file's checksum. The index is read
and checked before anything else, and on the web it is the first thing
that arrives. A table in a file of its own would fail `Bake::check` ("the
pack has this file and the sources don't").

A late picture is also drawn wrong. ADR-0128 §5 says it "is drawn as
nothing that frame"; `Renderer::draw_sprite`
(`crates/app/src/render.rs:582-593`) paints `MISSING_COLOR` and logs a
warning. That shows as soon as a first frame doesn't wait for pictures.

**A late sound.** Today a short-path game can't lose a late sound on the
web only because `BasicData::load` reads every sound through the
manifest's check (`audio.rs:1168-1171`). This ticket removes that read,
and `Player::load` (`crates/platform/src/audio/player.rs:580-593`) reads
each sound once and never again.

**Either order with 4174** (a sound that arrives late plays from then on):
if 4174 is done, nothing to do; if not, the short path's load on the web
still waits for the manifest's sound files (`Bundle::arrived`), as the
player never reads a missing one again, and a test holds it.

Amended 2026-12-22 (audit): sizes go in the pack's index in place of 24-byte heads, and the web is judged by the bytes its first frame waits for, not by read time.

## Nick input

None.

## Scope

**In:**
- **Each entry of the pack's index holds its picture's size**, if the
  file is one (`Entry`, `crates/assets/src/pack.rs:192`): `Bake::bake`
  fills it for every file a format of `ImageInfo` claims and decodes, from
  the source. A picture that doesn't decode has none, and its load says
  why as today. This moves `pack::VERSION`. `SourceFile` stays 32 bytes
  (its `const` assert): the layers keep the sizes in a table of the
  pictures alone.
- **`Bundle::image_size(path) -> Option<ImageInfo>`** (name to taste): the
  size the layer that serves `path` knows without reading the file. A pack
  opened by its index answers it (`Files::Source` and `Files::Pack`),
  through `ImageInfo::checked`; every other layer answers `None`. So a
  loose picture laid over the pack is read, and its own size wins.
- `ImageTable::load_with` asks it first, and reads the file otherwise.
- `Bake::check` compares each size in the index with the file's.
- **The audio manifest is baked**, its sounds' lengths included.
  `BasicGame::bake` (`crates/platform/src/basic.rs:442`) adds it, and only
  when the bundle has `AUDIO_RON`: `BasicData::bake(stamp)` sees no bundle,
  and `Bake::asset` of a missing file is an error. `BasicData::formats`
  registers `Packed::<AudioManifest>`.
- **The files the first frame reads are laid first.** `BasicGame::bake`
  calls `Bake::first` for `en.ron`, `keymap.ron`, `palette.ron`, `font`,
  `audio.ron`, the files the game's own part reads (found at the bake with
  `bundle::recording`) and the sound cues' files. A pack takes at most
  `MAX_FIRST` (256) names, so past 200 the files give way to their
  folders. If `BasicGame::start` waits for its pack when this is worked,
  it waits for these names and no others. If it still doesn't wait, leave
  this part out: it gains nothing alone.
- `draw_sprite` draws nothing, and logs nothing, for a picture that hasn't
  arrived (`Bundle::arrived(path)` is false), and keeps `MISSING_COLOR`
  for one that is really missing.
- **Either order with 3855** (files read by their formats): if 3855 is
  done, its call of `DecodeCx` that gives a named picture's size asks
  `Bundle::image_size` first; if not, nothing to do (3855 asks it when it
  adds the call).
- **Either order with 4163:** if 4163 is done, the language packs a
  short-path game bakes (`lang/<tag>/lang.ron`) join the files laid
  first; if not, nothing to do (4163 lays them).
- **Either order with 3315:** if 3315 is done, give the bytes a start
  reads from the Playdate's source before and after; if not, nothing to do
  (3315 counts them).

**Out (do not do):**
- A one-bit game over a pack read file by file: 3220.
- Fewer copies for each read of a pack (2267 does it).
- Opening a pack read whole lazily: done by 3842.
- A pack opened whole with `Pack::open` and laid with `Pack::into_layer`:
  it is a plain table, and reads its pictures as today.
- Smaller sizes of a picture (3851 does it).

**Estimated size:** about 900 lines (code 350, tests 450, docs 100).

**Split:** past 900 lines, split off the web half (steps 5 and 6) into a
new ticket.

## Implementation steps

0. Measure before any change, on the biggest short-path pack you can find
   or make (`shuyi new`, with real art in it): native, the time of these
   whole reads; web, the pack's bytes that must arrive before the first
   frame, and how many of them are pictures and sounds. Stop, and close
   the ticket with the numbers in its completion notes, only if the native
   reads cost under 20 ms, the web's pictures and sounds are under 3 MB
   (about a second at 25 Mbit/s: 3 × 8 / 25), and 3315 isn't done.
1. Add the size to `Entry`, `Bake::bake` and `Bake::check`, and bump
   `pack::VERSION`.
2. `Bundle::image_size`, over the two kinds of layer that keep an index.
3. `ImageTable::load_with` asks it.
4. Bake the audio manifest in `BasicGame::bake`; register its format.
5. Lay the first frame's files first, and wait for those alone.
6. `draw_sprite` for a picture that hasn't arrived.
7. Write the ADR (the index's new field, what a layer over the pack does),
   `docs/formats.md`'s pack section and the book's line.

## Acceptance criteria

- [ ] Step 0's numbers are in the completion notes, with the choice they
      led to.
- [ ] **Guard:** a test over a counting `Source`: on a pack with PNG,
      one-bit and LZ4-compressed pictures and with sounds,
      `BasicData::load` reads no picture and no sound file.
- [ ] **Guard:** a test over a streaming `Source` where only the files
      laid first have arrived: `BasicData::load` succeeds.
- [ ] A loose picture of another size laid over the pack gives its own
      size; a size of 0 or over `MAX_SIDE` in a crafted index is an error,
      never a panic.
- [ ] A bake round-trip test: the baked manifest equals the one decoded
      from the sources, lengths included. A game with no `audio.ron`
      bakes.
- [ ] A picture that hasn't arrived draws nothing and logs nothing; one
      that is missing draws `MISSING_COLOR` and logs once.
- [ ] The bytes a packed start reads, before and after, are in the
      completion notes, with a `Behaviour:` line for the pack's version.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the size in the index for each picture format whose feature is on;
  a file that is no picture has none; `Bake::check` on a wrong size.
- The counting-source, streaming-source, overlaid-picture and round-trip
  tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
