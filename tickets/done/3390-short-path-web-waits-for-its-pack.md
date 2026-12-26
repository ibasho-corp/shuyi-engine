---
id: "3390"
title: "A short-path game's web release waits for its streamed pack before it loads, instead of failing for good when the pack is late"
type: bug
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
touches: ["crates/platform/src/basic.rs", "crates/platform/src/app.rs", "crates/assets/src/format.rs", "crates/assets/src/image.rs", "examples/hello-grid/src/loading.rs", "examples/hello-grid/src/lib.rs"]
---

# 3390 — A short-path game's web release waits for its streamed pack

## Context

Found by the audit of 2026-12-22, by four auditors on their own. Read in
the code, not yet reproduced in a browser: step 1 does that.

3318 (done) made a web release's page start the game when the pack's
header and index have arrived (`crates/cli/web/pack-file.js:96-104`). The
rest streams in between frames. A file whose bytes are not there yet reads
as missing (`SourceError::NotYet`, `crates/app/src/pack_file/stream.rs:152`),
so a load has to wait with `Bundle::arrived` and `Progress::Wait`
(`docs/formats.md:1950-1955`). Only Hello, Grid was given such a load
(`examples/hello-grid/src/loading.rs:188`). 3318's `Behaviour:` line names
the hazard and hands on `game#1298` alone.

Every game `shuyi new` makes is on the short path and has the `packed`
feature, which a release web export turns on. There:

- `BasicGame::start` (`crates/platform/src/basic.rs:456`) uses
  `Start::new`: one load, on the second frame. `preview_start` (`:512`)
  does the same.
- `BasicData::load` (`crates/ui/src/basic.rs:197`) reads the English, the
  keymap, the palette, the font, `audio.ron` with every sound it names,
  every picture and the game's own part in that one call.
- A file that is late becomes an error. `Formats::read`
  (`crates/assets/src/format.rs:1237`) and `ImageTable::load_with`
  (`crates/assets/src/image.rs:337`) even decode an empty file in its
  place, so a late picture is reported as a broken PNG.
- `App::loaded` (`crates/platform/src/app.rs:1478`) then sets
  `Phase::Failed`, which nothing leaves. The player sees an error page
  while the pack finishes behind it, and only a reload helps.

**When it happens.** The `.wasm` and the pack download together, so the
template's own small pack normally wins. The load fails when the pack is
still arriving as the `.wasm` starts: a pack bigger than the `.wasm`
(3.76 MB for Hello, Grid in 3318), a cached `.wasm` with a new pack, or a
stalled response. In 3318's table, at 25 Mbit/s a response, the card came
at 1,323 ms and a 26.2 MB pack ended at 8,401 ms.

CI can't see it: its one packed web boot is Hello, Grid, from a local
server.

Hello, Grid has a small case of the same fault. Its sounds are read after
the first game frame (`crates/app/src/backend.rs:235`), `sfx` is not in
`hello_grid::FIRST` (`examples/hello-grid/src/lib.rs:259`), and
`Player::load` keeps a sound that was late as `None` for the whole run
(4174 fixes that for every game).

**Either order with 3353:** if 3353 is done, `BasicGame::start` already
loads in steps: put this ticket's wait before its first file; if not, this
ticket moves `BasicGame::start` to `Start::in_steps` with the load as one
step, and 3353 splits that step into a file a step.

The first release waits for it: Nick put it on 2005's list on 2026-12-23
(`D-2026-12-23.1`).

## Nick input

None.

## Scope

**In:**
- **One wait, in `shuyi-platform`.** A small public type, for example
  `Arrivals::of(&Bundle, &[&str])`, whose `poll(&Bundle)` answers a count
  to show, a wait, or that all has arrived. It is Hello, Grid's
  alternation of `Progress::Of` and `Progress::Wait`, moved. No `std`.
  Its public types follow ADR-0039.
- **`BasicGame::start` and `preview_start`** use `Start::in_steps`: the
  first call builds the bundle; while `bundle.arrived("")` is false, the
  steps count and wait; then today's whole load runs in the same call.
  Where nothing waits (desktop, headless, an embedded build) no count is
  given and the load is one step in one frame, as today.
- **The count** is over the bundle's top-level folders and root files,
  listed once. Not one `arrived(path)` for each file: `arrived` walks the
  whole index each time (`crates/assets/src/pack/source.rs:205`).
- **Hello, Grid** uses the shared wait. Its `FIRST` stays as it is.
- **A file the bundle has but can't read now is said so.** The four
  `bundle.bytes(path).unwrap_or_default()` of `format.rs:999`,
  `format.rs:1237`, `image.rs:319` and `image.rs:337` give a missing-file
  error with the text `load_versions` already uses (`format.rs:1213`),
  not a decode of nothing.
- Docs: `docs/formats.md`'s *A game on the short path* bullet,
  `docs/platform-backends.md`'s part on loads in steps, the book's
  `targets-and-export.md`, and one line in `skills/shuyi-ship/SKILL.md`
  for a game that leaves the short path.

**Out (do not do):**
- A sound that arrives after the game started, Hello, Grid's `sfx/` among
  them (4174 does it, for every game with its own load).
- A first frame before the whole pack is in. `BasicData::load` reads every
  picture and sound, so the wait is for everything, and a 26 MB pack at
  25 Mbit/s starts after about 8.4 s, over the web profile's 5 s budget.
  That beats an error page. Reading less at the start is 3845's.
- A file a step on the Playdate (3353 does it).
- The page's own progress and errors before the game starts (3052).
- A `packed` feature for Snake (3536).

## Implementation steps

1. Reproduce it. Make a game with `shuyi new`, add about 10 MB of
   pictures, export the web in release, and serve it from a small server
   that sends the pack slower than the `.wasm`. Note what the page shows.
2. Move the waiting half of `loading::in_steps` into `shuyi-platform` and
   use it in Hello, Grid. Its tests in `examples/hello-grid/tests/it/pack.rs`
   keep their cases.
3. Change `BasicGame::start` and `preview_start`. The stamp from `made()`
   is taken before the load and stays right: a pack layer stands for its
   content hash.
4. The four reads above.
5. The docs. Then step 1's page again.

## Acceptance criteria

- [x] **Guard:** a `shuyi-platform` test runs a `BasicGame` through `App`
      over a baked pack behind a source that arrives in parts (as
      `Streaming` in Hello, Grid's `pack.rs`). With the index alone and
      with half the pack, the card shows with a count and the game isn't
      failed; when the last part arrives, the first screen shows.
- [x] The same test with a source that breaks half way ends in the
      missing file's error, and doesn't wait on.
- [x] A test fails if `BasicGame::start` or `preview_start` is a
      `Loader::Once` again.
- [x] Over an embedded layer the load ends in the frame it ends in today,
      with no count on the card, and existing session records and goldens
      don't change.
- [x] A session recorded while the load waited plays back over embedded
      files to the same hashes.
- [x] A picture, a text and a `.meta` file whose bytes are `None` give a
      missing-file error that names the file, and no "not a PNG".
- [x] Step 1's page starts the game after the fix. The notes give the
      sizes, the link speed and the times before and after.
- [x] A `Behaviour:` line says that a short-path game now waits for its
      whole pack on the web.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the wait's answers for nothing, part and all arrived, and for a
  failed source; the four reads.
- Integration: the `App` tests above; Hello, Grid's streamed load.
- By hand: the throttled page, before and after.

## Completion notes

A game on the short path waits for its whole streamed pack, its card
counting the pack's folders and root files, and then loads.

- **`shuyi_platform::Arrivals`** (`crates/platform/src/arrivals.rs`):
  `Arrivals::of(&[paths])` or `Arrivals::whole(&Bundle)`, and
  `poll(&Bundle)`, which gives the `Progress::Of` or `Progress::Wait` a
  load's step returns, or `None` once everything has arrived. A path that
  has arrived isn't asked for again.
- **`BasicGame::start` and `preview_start`** load in steps over it, the load
  one step. Where nothing arrives in time it is the second frame's one
  step, with no count, as before.
- **Hello, Grid** waits with it. `FIRST` and the tests are as they were.
- **A file the bundle has and can't read now** gives `file not found in
  asset bundle: a layer has it but can't read it now` (code
  missing-file) from `Formats::load`, `load_under`, `load_each`,
  `check_import_settings`, `ImageTable::load` and `load_with`.

**The throttled page.** A game of `shuyi new` with ten 600 × 600 pictures
of noise, `cargo shuyi export web --release`, in headless Edge on Nick's
machine, from a local server that sends the pack at 25 Mbit/s and the
rest at full speed. The `.wasm` is 4.2 MB (without `wasm-opt`), the pack
11,413,781 bytes. Times are from the navigation:

| | Before (`7d18f61fc`) | After |
| --- | --- | --- |
| `.wasm` arrived | 74 ms | 92 ms |
| First picture of the game | 350 ms: the error page, for good ("not a valid PNG file" for each picture) | 281 ms: the card with its bar |
| Pack arrived | 3,806 ms | 3,782 ms |
| Title screen | never | 4,473 ms |

**Deviations:**
- `poll` answers with `Option<Progress<G>>`, not an enum of its own: a step
  returns it as it is.
- `Bake::bake` read a file the same way and would have baked an unreadable
  one as empty: it is refused with the same error (rule 14, the same class).
- The export ran with `wasm_opt: optional`, before and after.

Guard: `it_waits_for_its_whole_pack_with_a_count_then_shows_its_first_screen` and `its_starts_load_in_steps` (`crates/platform/src/basic/tests/streamed.rs`) hold both starts; `a_file_that_cant_be_read_now_is_missing_by_name_never_decoded_as_empty` (`crates/assets/src/pack/first_tests.rs`) holds every reader that walks a bundle.
Follow-ups: none
Behaviour: shuyi-platform: on the web, a game on the short path (`BasicGame`) waits for its whole streamed pack before it loads, its card showing a bar, where it failed for good on a late file.
Behaviour: shuyi-assets: a file a bundle has but can't read now (not arrived, or a failed read) is a missing-file error that names it, where it was decoded as an empty file ("not a valid PNG file"); a bake of such a bundle is refused.
Game: nothing to adopt, the game doesn't use `BasicGame` and its own start already waits for its whole pack.
Coordinated: told 3857, 4261, 4322 and 4514 before the first edit. 3857 and 4322 write other sections of `docs/formats.md`.

No break: nothing public changed its shape. Searched the game's repository
for `BasicGame` and `arrived`: its start waits with `when_files_arrived`.
No direction, module or move is
added, so no guide in `docs/guides/` changes.
