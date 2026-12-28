---
id: "4173"
title: "A web game's screen never goes black while its sounds load: the browser is asked about all of them together, and never about a WAV the engine made"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4173 — A web game's screen never goes black while its sounds load: the browser is asked about all of them together, and never about a WAV the engine made

## Context

Found by the audit of 2026-12-22, by reading the code. Nobody has timed it
in a browser yet: step 1 does.

When a web game has loaded, its first picture shows, and then the canvas is
black for at least one frame per sound file:

- `run` (`crates/app/src/lib.rs:705-710`) awaits `platform.start(..)` inside
  the frame loop. That awaits `Player::load`
  (`crates/platform/src/audio/player.rs:571-593`), which awaits
  `Backend::load_sound_file` for one file after another.
- On wasm32 `InHouse::load_sound` (`crates/app/src/audio/in_house.rs:1291`)
  first awaits `web::vetted` (`:1603`). It starts the browser's
  `decodeAudioData` and asks for the answer in the same call. A promise
  can't settle inside one wasm call, so the answer is always "not yet", and
  the code awaits `next_frame()` at least once.
- In those frames nothing calls `App::frame`, `App::present_again`,
  `Macroquad::hold_input` or `pack_file::pump`. macroquad 0.4.16's
  `begin_frame` clears the canvas to black (its `src/lib.rs:307` and
  `:401-410`), and nothing is drawn over it.

So N files cost at least N black frames. By arithmetic, at 60 Hz: 2 files
(Snake, Trails) 33 ms, a new game's 4 files 67 ms, 60 files 1.0 s. The wheel
and the fullscreen shortcut are missed in those frames. Keys and clicks
aren't: `InputStream` (`crates/app/src/keys.rs`) replays them later.

Most of the asking protects nothing. ADR-0075 (*What the web hands the
adapters*) asks the browser first because a library's panic stops a wasm
program. But a `.sfx.ron`, `.flac` or `.mp3` sound reaches `load_sound` as a
WAV that our own code wrote: the game's sound hook renders the first
(`audio::playable`), and the default `load_sound_file` decodes the others
(`decode_to_wav`). Every sound of a new game, Hello, Grid, Snake and Trails
is a `.sfx.ron`.

There is a second waste in the same loop: a file that two cues name is
decoded and put in the bank twice. The Playdate's `Speaker` keeps a
`loaded` map by path for this; `InHouse` has none.

No earlier ticket fixed this. The loop's own `WebFrame::Skip` arm
(`lib.rs:665-670`) shows the pattern: hold the input, present the last
frame again, then the next frame.

## Nick input

None.

## Scope

**In:**

- All files that need the browser's word are asked about before the first
  wait, at most 16 at a time (each ask copies the file's bytes in
  `sound.js`). The wait is then about the slowest file's, not the sum.
- While answers are out, each frame pumps the pack, holds the input and
  presents the game's last frame again. The game steps nothing, so no
  sound or music asked for in its first frames is lost.
- A name that `decode_to_wav` turns into a WAV (`.sfx.ron`, `.flac`,
  `.mp3`) is never asked about.
- `InHouse` readies a file once, whatever number of cues name it.
- An ADR that amends ADR-0075's section, with the risk taken: a game whose
  own hook hands a damaged WAV under a `.sfx.ron`, `.flac` or `.mp3` name
  is no longer checked first.
- **Either order with 4167** (a frame the game isn't due for runs no wasm,
  so the held input goes): if 4167 is done, bring back no more of
  `hold_input` than this wait needs; if not, use it as it is, and 4167
  keeps it for this wait alone.

**Out (do not do):**

- `.wav` and `.ogg` sounds loading with no check: they keep it.
- Music tracks and voice clips (`load_music`): 4175.
- A sound whose bytes haven't arrived yet: 4174.
- Handing a `.flac` or `.mp3` effect's own bytes to the mixer (4618 does
  it, after this ticket, and then asks the browser about them).
- Decoding on worker threads on the desktop. ADR-0128 §2 keeps sound
  effects decoded at start, and nobody has measured a cost there.
- `crates/cli/web/sound.js`: it already numbers its asks, so any number
  can be out at once. No plugin version changes.

## Implementation steps

1. **See it fail.** Give `tools/web-check/check.py`'s `boot` mode a flag
   `--no-black`. An init script wraps `requestAnimationFrame`: after each
   callback, in the same task, it reads 64 spread pixels of the canvas with
   `gl.readPixels`. A frame of one colour after a frame of more than one,
   in the first 3 seconds, is a failure that says how many there were. Run
   it on Hello, Grid's and Snake's release pages on `main`, and write the
   counts in the completion notes. If no black frame shows, stop, say so
   here and to the user: the rest of the ticket rests on it.
2. **`shuyi_assets::audio`** (`audio/decode.rs`): `pub fn
   decodes_to_wav(name: &str) -> bool`, true for the names
   `decode_to_wav` handles (`is_sfx(name) || Coded::of(name).is_some()`).
3. **`crates/app/src/audio/in_house/vets.rs`**, compiled on every target so
   native tests run it: `Vets`, one entry per file name (`Queued`,
   `Asked(u32)`, `Answered(bool)`), over a small trait `Browser { fn
   ask(&mut self, bytes: &[u8]) -> u32; fn answer(&self, number: u32) ->
   Option<bool>; }`. Methods: `ask(names, files)`, `poll(files)` (takes the
   answers and tops up to 16 out), `pending()`, `answer(name)`. On wasm32
   the trait is `shuyi_sound_out::web::vet` and `vetted`.
4. **`InHouse::load_sound_file`** overrides the default on both targets:
   - a file already in `banked: BTreeMap<String, SoundId>` gives a new
     `Clip::Effect` on the same place, with its own `rate` and `voices`;
   - otherwise it reads and decodes as the default does. On wasm32 a file
     `Vets` answered `false` for is `UNREAD`, and one it answered `true`
     for, or that `decodes_to_wav` names, goes to `load_effect` with no
     await. A file never asked about awaits `web::vetted` as now, so any
     other caller of `Player::load` stays safe.
   Only sounds a game adds at run time are removed (`remove_sound`), and
   those are never in `banked`: say so in its doc comment.
5. **`backend.rs` and `lib.rs`.** On wasm32, `Macroquad::ask_sounds(manifest,
   files)` starts step 3 for each distinct file of the manifest, and
   `Macroquad::sounds_pending(files) -> bool` polls it. `run`, before
   `platform.start`:
   `while platform.sounds_pending(..) { next_frame().await;
   pack_file::pump(); platform.hold_input(); app.present_again(&mut
   platform); }`. Clone the manifest first: `present_again` borrows `app`.
   The game's clock needs nothing, as `App::loaded` restarted it.
6. The ADR (the `write-adr` skill), `in_house.rs`'s module doc (*What the
   web hands the adapters*), and `Macroquad::start`'s doc comment.
7. Add `--no-black` to the `web-render` job's boots of the examples
   (`.github/workflows/ci.yml`, *Every example's web build boots*).

## Acceptance criteria

- [ ] Step 1's black-frame counts on `main` are in the completion notes, and
      the same pages show none after the change. Neither does Snake's page in
      a scratch copy whose two sounds are `.wav` files, which are asked
      about and so take the waiting path.
- [ ] With a fake `Browser` whose answers take k polls, 40 files are all
      answered after 3k polls (three rounds of 16), and never more than 16
      are out.
- [ ] A `.sfx.ron`, a `.flac` and a `.mp3` name are never asked about; a
      `.wav` and an `.ogg` name are.
- [ ] Two cues that name one file take one place in the bank. A volume, a
      rate or a stop of one leaves the other as it is.
- [ ] A file the browser refuses is still the player's warning, with its
      text unchanged, and the game goes on.
- [ ] **Guard:** the `web-render` job fails an example's page that shows a
      frame of one colour after its first picture, and a checker fixture
      page that does so is red (`check.py fixtures`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally, `cargo clippy -p shuyi-app --target wasm32-unknown-unknown` included.

## Tests required

- Unit: `Vets` over the fake `Browser` (rounds, the cap, a refusal, a name
  asked twice); `decodes_to_wav` on each extension.
- Unit (`in_house/tests.rs`): the shared file's one place, and two cues of
  it played, stopped and set apart.
- Integration: `check.py --no-black` on the examples, and its red fixture.

## Progress

- Step 1: `--no-black` and its fixture are in; on `main` (5428a61ec)
  Hello, Grid shows 4 black frames and Snake 2, three runs each.
- Steps 2 to 7: the code, its tests, ADR-0267, the README and `ci.yml` are
  in. Hello, Grid shows none after the change.
- Next: Snake, Trails and Snake with `.wav` sounds in the browser, the fast
  gates, the notes, the hand-over to 4167, then the PR.

## Completion notes

*(Filled in by the session that completes the ticket: the counts before and
after, a `Guard:` line, a `Behaviour:` line for shuyi-app (a web game holds
its first picture while its sounds are checked), `Follow-ups:`.)*
