---
id: "2020"
title: "Fuzzing in CI: cargo-fuzz over every registered format, crash inputs kept as regression tests, and a threat model for untrusted files"
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 2020 — Fuzzing every registered format in CI

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6 and
Unreal 5.8.

- **Bevy** fuzzes in CI: a job runs `cargo fuzz run` on every target of
  `bevy_ecs`, 100 000 runs each
  (<https://github.com/bevyengine/bevy/blob/main/.github/workflows/ci.yml>).
- **Godot:** in 2026 a heap out-of-bounds write was found in its binary
  resource loader, reached from an untrusted `.res` file, and Godot
  classed it as not a security issue
  (<https://seclists.org/oss-sec/2026/q4/159>). Which files an engine
  treats as hostile is better written down before a report arrives.

**What Shuyi has today:**

- ADR-0007 §5: bytes may come from mods or downloads, so a decoder never
  panics, has size limits, and has "a fuzz test (`cargo fuzz` target or
  a property test over random bytes)". Every format took the property
  test.
- `crates/assets/src/format/builtin_tests.rs`: a property test per
  built-in format (proptest's default 256 cases): random bytes, bytes
  after a format's magic, shaped PNG, one-bit, WAV and Ogg headers, and
  the engine's RON fixtures with up to three characters changed.
- `crates/assets/src/pack/tests.rs`: 64 cases each, among them
  `a_pack_changed_under_a_right_checksum_never_panics`, which makes the
  checksum right again (`resummed`) so a changed index and changed files
  reach `postcard` and `lz4_flex`.
- `format::decode_with` refuses a file over its format's `max_bytes` or
  the registry's `Limits` before decoding (ADR-0019 §4). The pack caps
  its files, their total and the LZ4 ratio (`MAX_FILES`,
  `MAX_UNPACKED_BYTES`, `MAX_RATIO` in `crates/assets/src/pack.rs`).
- The root `Cargo.toml` forbids `unsafe` (`unsafe_code = "forbid"`;
  `shuyi-app` has `deny`, for its web pads). Godot's kind of bug, memory
  corruption, can't come from the engine's own decoders. What is left: a
  panic, memory or time without bound, two results from the same bytes,
  and `unsafe` inside a dependency.

**What it doesn't have:** coverage-guided fuzzing, a `fuzz/` folder or a
CI job (the only mention of `cargo fuzz` is ADR-0007 §5), a folder of
inputs that once crashed, and a threat model. "Never a panic" in
`docs/formats.md` is one rule, and `SECURITY.md` (2005) will be a
disclosure policy.

**What brings more untrusted bytes:** 2207 (layers of a player's files,
for game#1012 and game#1014, the game's mods), 2203 (more decoders
behind features), the parked sound-source and library decoder adapters
(2210, selected by 2902), the parked network messages (1140), and scripts.
2101 (done) made `shuyi-script`: a mod's Rhai text goes through
`Runtime::compile`, then `run` or `call`, inside `Limits`
(`crates/script/src/limits.rs`: operations, text, list and map sizes,
variables, call and expression depth). Its tests
(`crates/script/src/tests.rs`) check each limit on scripts written by
hand, and its one property test varies the view, not the source.
Nothing feeds it random text.

**When:** MVP. Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it. If this ticket is split, only its first
part joins the MVP and 2005's `blocked_by`; the rest is After MVP.

**Why it matters:**

- The property tests explore shapes written by hand. libFuzzer follows
  the branches the code takes, keeps the inputs that reach new ones, and
  limits memory and time per input. It finds what the shapes miss: a
  header that asks for a huge allocation, nesting deep enough to
  overflow the stack, a slow path.
- The game first: once mods ship through 2207, a mod's file that crashes
  a decoder crashes the game, and so does a mod's script that makes
  the sandbox panic, overflow the stack or hang.
- Other 2D games: any game with mods, shared levels or downloaded
  content reads files it didn't ship.
- The end goal (2026-10-19): an agent that adds a format registers it,
  and the harness covers it with no fuzz code of the agent's own.

## Nick input

None. The license exception below is for a crate that never ships, so
it is technical.

## Scope

**In:**

- **The drivers, in `shuyi-assets` behind a new `fuzz` feature**
  (`crates/assets/src/fuzz.rs`; `#[cfg(feature = "fuzz")] pub mod fuzz;`
  in `crates/assets/src/lib.rs`; `fuzz = ["std", "png",
  "sample-actions"]` in `crates/assets/Cargo.toml`, with a comment
  saying what it is for). They are ordinary Rust on stable, so
  the gates lint and test them (the crate's dev-dependency on itself
  turns the feature on, below), and they sit inside the crate, so they
  reach its private parts without making those parts public. The
  drivers panic on purpose when a check fails, so each public one has a
  `# Panics` section in its doc comment (clippy's pedantic
  `missing_panics_doc`).
  - **Sample types of its own**, private to `fuzz.rs`, for the formats
    of a game's types: a two-variant `Shot` enum (`Serialize`,
    `Deserialize`, `PartialEq`), a `Table { rows: Vec<u8> }` kind, a
    `terrain` function for two terrains (`plain`, `water`), a
    `MapFormat` with two looks, and a `DialogueLimits` with the numbers
    of `dialogue::tests::LIMITS` (that module is test-only, so the
    numbers are written again). `builtin_tests.rs` and `pack/tests.rs`
    keep theirs: their assertions and the pack's pinned snapshot depend
    on them.
  - **`fuzz::fixtures() -> &'static Bundle`**, the files the formats
    name, built once in a `OnceLock` from a table of static bytes with
    `bundle::Layer::table` (paths sorted): a PNG header of 128 × 16 at
    `fonts/atlas.png`, a WAV header at `audio/sfx/tick.wav`, and the
    screen text at `lang/en/ui.ron` and `lang/xx/ui.ron` (the values
    `builtin_tests.rs`'s `fixtures()` holds today). `builtin_tests.rs`'s
    `fixtures()` is removed, and its `decodes` uses this one, so there
    is one copy. Its helpers (`bundle`, `wav`, `png_header`) stay where
    they are: the static table needs none of them.
  - **`fuzz::registry() -> &'static Formats`**, built once in a
    `OnceLock`:
    - `Formats::standard()`, with `png` on, so `image::Png` decodes
      pixels;
    - the formats a game registers, with the sample types:
      `KeymapRon<keymap::sample::Action>`, `MapText::new(<the MapFormat>,
      terrain)`, `CinematicRon<Shot>`, `LangPackRon::new(<the limits>,
      &NoTokens)`, `ron::Ron<Table>`, and (since this ticket was written)
      `TerrainTilesRon`, `PictureSetRon` and `parts::PartsRon`. `Dlg<NoDirective>` is standard
      already; a game's directive type stays with the property test;
    - `pack::Packed<K>` for every engine kind the pack bakes (each kind
      of `every_kind()` in `crates/assets/src/pack/tests.rs`, with this
      module's sample types): today the kinds ADR-0023 §6 lists
      (`ImageInfo`, `Image`, `Sound`, `MusicTrack`, `AudioManifest`,
      `CreditsFile`, `FontAtlasDef`, `PaletteDef`, `Lighting`, `Names`,
      `DialogueFile<NoDirective>`, `GridMap<u8, NoFeature>`,
      `KeymapDef<sample::Action>`, `CinematicFile<Shot>`, `LangPack`,
      `TargetProfile`), the one-bit `PatternMapDef`, which that list
      lacks, `Table`, and `Atlas`, which `every_kind()` gained.
  - **The walk over the registry:** the private `Kind` trait in
    `crates/assets/src/format.rs` gets a method, under
    `cfg(feature = "fuzz")`, that runs each of its kind's formats on the
    bytes through `format::decode_with` (so the limits hold). It takes
    the bytes, a `DecodeCx`, and a function from a format's id and
    extensions to the path to decode it at, or `None` to skip that
    format. It returns, per format run, a crate-private
    `Outcome { kind: &'static str, format: &'static str, sniffed: bool,
    result: Result<(), Vec<ContentError>> }` (`Debug`, `PartialEq`). The
    asset is dropped, since `AssetKind` asks for no `PartialEq`;
    `ContentError` is `PartialEq`. `Formats` gets a crate-private method
    that collects them over every kind, in registration order.
  - **`fuzz::formats(input: &[u8])`**: makes the same pass over
    `input` twice and asserts the two lists of outcomes are equal: the
    same sniff answer, and both decoded or the same errors. A pass is
    two walks:
    - every format alone (`DecodeCx::new()`, at
      `a.<its first extension>`, or `a` when it claims none);
    - then, inside `fixtures()` (`DecodeCx::in_bundle`), the formats
      that read other files a file names, each at the path where it
      finds them. Today there are four: `font-atlas` at
      `fonts/atlas.ron`, `audio-manifest` at `audio/audio.ron`,
      `lang-pack` at `lang/xx/lang.ron`, and `atlas` (a sprite atlas's
      folder) at `sprites/atlas.ron`. The path function skips every
      other format in this walk.
    - Every input goes through every format; there is no selector byte.
      That is slower per input, but a seed is a plain file, and a kept
      input still reaches the same format after another is registered
      (an index into the registry would move).
  - The drivers take the registry as an argument inside the crate
    (`fuzz::formats` passes `registry()` to a crate-private function),
    so unit tests can hand them a registry of toy formats.
  - **`fuzz::pack(input: &[u8])`**, with the stamp `"fuzz"`:
    1. `pack::info` and `Pack::open` on `input` as it is (the header,
       version and checksum paths);
    2. `input` read as a plan for a pack, written with `pack::write`
       (stamp `"fuzz"`, no target), changed, its header's checksum made
       right again with a crate-private `pack::resum`, and opened with
       `Pack::open`. The plan, written in the function's doc comment:
       - the first byte modulo 4 is the number of files, at the paths
         `f0`, `f1`, `f2`;
       - each file is one byte that picks its content (0 is
         `Content::Raw`; any other value `b` is `Content::Baked` under
         the `AssetKind::NAME` of entry `b % n` of the `Packed` list
         above, `n` its length), one byte of length, then that many
         bytes (fewer when `input` ends first);
       - what is left comes in groups of three bytes, an offset
         (`u16`, little-endian) and a mask: each XORs the body's byte
         at `offset % (body length)` (the body is what follows the
         24-byte header), when there is a body.
       Every input gives a pack, the same pack each time, so no seed
       pack is needed;
    3. when it opens, each file's bytes go through the walk above, alone
       at the file's own path.
    Never call `Pack::into_layer`, which leaks on purpose: memory would
    grow per input, and LeakSanitizer reports it.
- **The script driver, in `shuyi-script` behind its own `fuzz` feature**
  (`crates/script/src/fuzz.rs`, `#[cfg(feature = "fuzz")] pub mod
  fuzz;` in `crates/script/src/lib.rs`, `fuzz = []` in
  `crates/script/Cargo.toml` with a comment). It sits in its own crate
  because `shuyi-assets` doesn't depend on `shuyi-script`; the feature
  adds no dependency, so `tools/layers.ron` doesn't change. A new
  dev-dependency of the crate on itself (`shuyi-script = { path = ".",
  features = ["fuzz"] }`) turns it on for its tests. Its public function
  has a `# Panics` section, as above.
  - **`fuzz::script(input: &[u8])`**: `input` read as UTF-8 (an input
    that isn't is skipped), compiled with `Runtime::new(Limits::new())`
    under the name `fuzz.rhai`; when it compiles, run with `run` on a
    small fixed view of its own (a private `Serialize` struct with an
    integer, a list of integers, a map and some text), read back as
    `Value`, and, when `has_function("main")`, called the same way with
    `call(.., "main", ..)`.
  - It does all of this twice, on two `Runtime`s, and asserts the two
    results are equal (`Result<Value, ScriptError>`; both are
    `PartialEq`). Every outcome is a value or a `ScriptError`; a panic,
    a stack overflow, a memory blow-up or a hang is a finding.
- **The fuzz crate, `fuzz/`**, outside the workspace: its own
  `[workspace]` table, `publish = false`, `license = "MIT OR
  Apache-2.0"`, `[package.metadata] cargo-fuzz = true`, and its
  `Cargo.lock` committed.
  - `fuzz_targets/formats.rs`, `fuzz_targets/pack.rs` and
    `fuzz_targets/script.rs`, each one `fuzz_target!` calling its
    driver.
  - Dependencies: `libfuzzer-sys` 0.4, and `shuyi-assets` and
    `shuyi-script` (by path, each with its `fuzz` feature).
  - A `.gitignore` for `target/`, `corpus/`, `artifacts/` and
    `coverage/`.
  - It builds on Linux, on a dated nightly, in CI only. Never on
    Windows, never on Nick's machine, never in the gates.
- **Kept inputs:** `crates/assets/tests/fuzz-regressions/formats/` and
  `crates/assets/tests/fuzz-regressions/pack/`, with a `README.md`
  saying what goes there and how files are named.
  - `crates/assets/tests/it/fuzz.rs` (a module of the `it` test
    program, `mod fuzz;` in `tests/it/main.rs`) runs every file of each
    folder through its driver, skipping the README.
  - The crate's dev-dependency on itself (`crates/assets/Cargo.toml`)
    gains the `fuzz` feature, so this runs on stable in `cargo test
    --workspace` on Windows, macOS and Linux, and on Nick's machine.
  - Two inputs to start, so the test isn't empty: an empty file in
    `formats/`, and a pack header with nothing after it in `pack/`.
  - The script's own: `crates/script/tests/fuzz-regressions/` with its
    `README.md`, replayed by `crates/script/tests/fuzz.rs` through
    `fuzz::script` on stable, the same way. One input to start: a script
    that nests deeper than `expression_depth`.
- **CI: `.github/workflows/fuzz.yml`**, on the pattern of `mutants.yml`.
  - Triggers: `pull_request`, a weekly `schedule` (`0 6 * * 0`, Sunday,
    away from Monday's mutants), and `workflow_dispatch`.
  - `.github/workflows/changes.yml` gets a second output, `assets`: true
    on any other event, and on a pull request that touches
    `crates/assets/`, `crates/core/`, `crates/script/`, `fuzz/`,
    `Cargo.lock` or
    `.github/workflows/fuzz.yml`. The fuzz jobs run when it is true and
    are skipped otherwise, which still reports a status.
  - One job per target, `fuzz (formats)`, `fuzz (pack)` and
    `fuzz (script)`, on
    `ubuntu-latest`, with `permissions: contents: read` and every action
    pinned by SHA as the other workflows pin them:
    - a dated nightly set once in the workflow's `env`
      (`FUZZ_TOOLCHAIN: nightly-YYYY-MM-DD`, the newest that builds on
      the day), installed with `rustup toolchain install --profile
      minimal`. A comment beside it says when it moves: when it no
      longer builds the fuzz crate, or cargo-fuzz needs a newer one, to
      the newest nightly that builds, in a PR of its own. It never moves
      with the stable pin in `rust-toolchain.toml`;
    - `cargo-fuzz` 0.13.2 (MIT OR Apache-2.0) installed as a tool, not a
      dependency (`cargo install --locked cargo-fuzz --version 0.13.2`);
    - `cargo fmt --manifest-path fuzz/Cargo.toml --check`: `cargo fmt
      --all` doesn't reach a crate outside the workspace, as with the
      templates;
    - cargo-deny over `fuzz/Cargo.toml` against the root `deny.toml`
      (the `cargo-deny-action` step `ci.yml` pins, with
      `manifest-path: fuzz/Cargo.toml`);
    - seeds, copied flat into `fuzz/corpus/<target>/`, each named by
      its `sha1sum` (as libFuzzer names its own) so two files of one
      name don't collide: for both targets, the kept inputs of
      `crates/assets/tests/fuzz-regressions/<target>/` (not the
      README); for `formats`, also the repository's own asset files:
      `examples/*/files/**`, `templates/**/crates/game/files/**`,
      `targets/*.ron` and `crates/assets/src/keymap/sample.ron`; for
      `script`, the kept inputs of `crates/script/tests/fuzz-regressions/`
      and every tracked `*.rhai` file (today
      `crates/script/tests/scripts/`). `pack` needs no more;
    - the corpus restored from the newest weekly cache
      (`actions/cache/restore`, a key per target with the run id,
      restored by its prefix);
    - `cargo +$FUZZ_TOOLCHAIN fuzz run <target> fuzz/corpus/<target> --
      -max_total_time=<seconds> -timeout=10 -rss_limit_mb=2048
      -malloc_limit_mb=512`: 60 seconds on a pull request, 900 per
      target on the weekly run (45 minutes in all).
      - 512 MiB is eight times the biggest allocation a small file may
        cause today: a PNG's pixels at `image::MAX_SIDE`, 4096 × 4096 ×
        4 bytes. An input that needs more is a finding.
      - cargo-fuzz's default build keeps debug assertions and overflow
        checks, so an arithmetic overflow is a crash. The job runs on
        64-bit Linux: an overflow that only a 32-bit `usize` reaches
        (the web build's) is not found here.
    - weekly only: `cargo fuzz cmin` on the corpus, then the corpus is
      saved to the cache (`actions/cache/save`; a pull request's run
      never saves);
    - on failure: `fuzz/artifacts/<target>/` is uploaded
      (`actions/upload-artifact`, pinned as in `mutants.yml`).
  - A crash fails the job. It becomes a bug ticket (the `write-ticket`
    skill), and its fix's PR puts the input, minimized with `cargo fuzz
    tmin` when that works, in its crate's `fuzz-regressions/`.
- **`deny.toml`:** `libfuzzer-sys` is `(MIT OR Apache-2.0) AND NCSA`
  (crates.io, 0.4.13). NCSA, the University of Illinois/NCSA license, is
  permissive and OSI-approved but isn't on ADR-0002 §8's list, which is
  the list for what ships. Add `{ crate = "libfuzzer-sys", allow =
  ["NCSA"] }` to `[licenses] exceptions`, with a comment: the fuzz crate
  never ships, and NCSA permits commercial use. Check the fuzz crate's
  other dependencies (`arbitrary`, `cc` and theirs) on the day; the
  job's cargo-deny step does it on every run. The workspace's own
  `cargo deny` never sees the fuzz crate.
- **The threat model:** a new section `## Untrusted files` in
  `docs/formats.md`, after *The rules*. Four short lists:
  - **untrusted:** every file a run-time layer brings (2207: mods, a
    player's levels), a mod's scripts, downloaded content, packs, saves
    and records a player shares, and later network messages (1140);
  - **promised** for registered formats and the pack: no undefined
    behaviour in the engine's decoders (`unsafe` is forbidden in
    `shuyi-assets`); no panic; memory within the documented limits
    (ADR-0019 §4, `MAX_SIDE`, the pack's limits); a decode that ends
    (the fuzz job's 10 seconds per input); the same result from the
    same bytes within a run (across machines: 2116); and for the script
    sandbox, that any text compiles and runs within its `Limits` to a
    value or a `ScriptError`, the same one each time, never a panic, a
    stack overflow or a hang;
  - **not promised:** a pack's authenticity (its checksum catches
    damage, not attackers: ADR-0023); which files a mod may replace (the
    game's mod rules); running untrusted native code (a format is a
    crate compiled in, ADR-0007 §2); what a script decides inside the
    sandbox (what it may change is the game's rules);
  - **read but not fuzzed here**, each with what tests it today:
    - the backend's decoders: `shuyi-app` hands PNG bytes to macroquad's
      `Image::from_file_with_format` (`crates/app/src/render.rs`,
      `crates/app/src/lib.rs`; `image` 0.24 with `png` 0.17), and sound
      bytes to quad-snd (`crates/app/src/audio.rs`; `audrey` with
      `lewton` and `hound`). For music,
      `crates/app/src/audio/native_music.rs` catches a panic in
      quad-snd's `Sound::load`. **From 2210 (done):** `shuyi-sound` has the
      shared source and decoder adapters, with property tests over damaged
      files and `sound-parity`'s `decoder-refuses` cells; no game path uses
      them yet. 3079 alone removes the reference backend;
    - files `shuyi-ui` and `shuyi-core` read from storage:
      `Profiles::from_ron` (`crates/ui/src/profiles.rs`), the key
      bindings (`crates/ui/src/input/bindings.rs`) and `SaveHeader`
      (`crates/core/src/save.rs`);
    - session records and replays (`crates/cli/src/contract/replay.rs`).
  - *Never a panic* in *The rules*, and *5. Testing it* under *Writing a
    format plugin*, say a registered format is also fuzzed in CI.
  - A short *Fuzzing* part: what runs where, and how to replay a crash
    on stable: put the input in its folder and run `cargo test -p
    shuyi-assets --test it fuzz` (a script's: `cargo test -p
    shuyi-script --test fuzz`).
- **How a format gets into the fuzz registry**, said in
  `docs/formats.md` and in one line each of
  `.claude/skills/work-ticket/SKILL.md` and
  `.claude/skills/write-ticket/SKILL.md`, beside their "fuzz-style
  test" lines, which stay:
  - a format in `Formats::standard()` is there already;
  - a format of a game's types gets a line in `fuzz::registry()` with a
    sample type;
  - an engine format behind a cargo feature adds that feature to
    `fuzz`'s list in `crates/assets/Cargo.toml`;
  - a format that reads other files a file names joins the walk inside
    `fixtures()`, and those files join `fixtures()`;
  - an engine kind the pack bakes (a line of `every_kind()` in
    `pack/tests.rs`) adds its `Packed<K>` to `fuzz::registry()`.
- **An ADR** (the `write-adr` skill, the next free number) that extends
  ADR-0007 §5:
  - registered formats, the pack and the script sandbox are fuzzed in
    CI, and the property
    tests stay required (they run on stable, everywhere);
  - the fuzz crate lives outside the workspace, on a nightly, in CI
    only;
  - every input goes through every format, and why;
  - kept inputs are replayed on stable;
  - the NCSA exception, and why.
  ADR-0007's row in `docs/adr/README.md` says it is extended by the new
  ADR.
- **Either order:**
  - with 2005 and 2849, and 1132 (parked) if it lands first: if
    `SECURITY.md` exists, link *Untrusted files* from it; if not, the
    ticket that writes it adds the link (**Either order with 2849:** if
    2849 is done, add the link to its *What counts* section; if not,
    2849 adds it);
  - with 2011 (done): add `/fuzz` to `.github/dependabot.yml`'s cargo
    update (as `directories: ["/", "/fuzz"]`);
  - with 2012 (done): `check-toolchain` checks only the stable pins,
    so `FUZZ_TOOLCHAIN` stays outside it. Add one line to its
    `bump-rust` skill's *Don'ts*: the fuzz nightly moves on its own, by
    the comment in `fuzz.yml`;
  - from 2203 (done): its features `jpeg`, `webp`, `qoi`, `jpeg-xl`,
    `flac` and `mp3` join `fuzz`'s list (`register_standard` registers
    their formats under them). Their fixtures are the constants of
    `crates/assets/src/format/codec_tests.rs`, over
    `tests/fixtures/formats/`; its `no_bytes_panic_a_codec`
    (`builtin_tests.rs`) is their property test today;
  - from 2116 (done): its `crates/assets/src/format/golden_tests.rs`
    takes its fixtures and inputs from `builtin_tests.rs`; point it at
    `crate::fuzz::fixtures()` when the one in `builtin_tests.rs` is
    removed, and its rows in `tests/golden/formats.ron` stay the same;
  - with 2224: if it is done, `Packed<ProportionalFont>` is in the
    registry (it is in `every_kind()`), the fixture font's page headers
    are in `fixtures()` (they move with the rest of `builtin_tests.rs`'s
    `fixtures()`), and `proportional-font` and `bmfont` join the walk
    inside `fixtures()`, each at its fixture's path, so that walk and
    its unit test have five formats; if not, 2224 adds them;
  - **From 2225 (done):** add `sfx` to `fuzz`'s list, and have the path
    function give the two `sfx` formats (`sfx::SfxRon`, `sfx::SfxDefRon`)
    `a.sfx.ron` in the walk of every format alone, since `SfxRon`
    refuses any other name;
  - with 2230: if it is done, register `Json<Table>` and a `Csv<T, R>`
    of a small kind and row type of `fuzz.rs`'s own in
    `fuzz::registry()`, and add the `json` and `csv` features to
    `fuzz`'s list; if not, 2230 adds them by the skills' line;
  - with 2515: both add a method to the private `Kind` trait. If 2515
    is done, add this ticket's method beside its `Formats::kinds()`,
    and the registry's coverage test may read the kind names and
    format ids from it; if not, 2515 adds its method beside this one;
  - with 2909 (parked research): if it is done, nothing to do: its
    report says how a video format joins this harness, and the ticket
    that builds one follows it; if not, nothing to do (2909 says how);
  - with 3054 (parked): if it is done, its `LeaderboardsRon` joins the
    registry as the skills' line says (a format in `Formats::standard()`
    is there already); if not, nothing to do (3054 adds it that way).

**Out (do not do):**
- the picture formats of 2293. **Either order with 2293:** if 2293 is
  done, its formats are fuzzed with the rest; if not, nothing to do
  (2293 adds each format to the fuzz list).

- OSS-Fuzz and ClusterFuzzLite: plain cargo-fuzz in Actions, as Bevy
  does.
- Fuzzing on Windows or on Nick's machine. The replay test is what runs
  there.
- Changing or removing the per-format property tests: they stay the
  fast gate on stable. Editing the open tickets that promise a
  "fuzz-style test": their property test still holds.
- A target for the backend's decoders in `shuyi-app`. The threat model
  names them. 2210's decoder adapters retain registry fuzz-style tests
  and input limits; third-party implementation fuzzing and 2573's
  comparative decoder probes have distinct coverage, stated explicitly.
- Network messages: 1140 adds its own target when messages exist.
- Files `shuyi-ui` and `shuyi-core` read from storage, and records and
  replays: if the threat model finds one that no random-bytes test
  covers, write a ticket for it.
- Signing packs (ADR-0023), and decoders giving the same result on
  every machine (2116).
- Changing `shuyi-script`'s `Limits` or its language. A crash the
  script target finds is fixed as step 6 says.
- The run-time layers that bring a player's files (2207). It should
  land before game#1014 ships mods to players, but neither ticket waits
  for the other.

## Implementation steps

1. Read ADR-0007 §5, ADR-0019 §4, ADR-0023,
   `crates/assets/src/format.rs`, `format/builtin_tests.rs`, `pack.rs`,
   `pack/tests.rs`, ADR-0093, `crates/script/src/lib.rs` and
   `limits.rs`, and `.github/workflows/mutants.yml` and `changes.yml`.
2. Add the `fuzz` feature (turned on in the crate's dev-dependency on
   itself), the walk on `Kind` and `Formats`, `pack::checksum` as
   `pub(crate)`, and `crates/assets/src/fuzz.rs` with its sample types,
   `fixtures()`, `registry()`, the two drivers and its unit tests.
   Remove `builtin_tests.rs`'s `fixtures()` and point its `decodes` at
   `crate::fuzz::fixtures()`.
3. Add `shuyi-script`'s `fuzz` feature, its dev-dependency on itself
   and `crates/script/src/fuzz.rs` with `fuzz::script` and its unit
   tests.
4. Add the two replay tests and the three starting inputs.
5. Add `fuzz/` in the layout `cargo fuzz init` makes, with the three
   targets.
6. Add the `assets` output to `changes.yml`, write `fuzz.yml`, and add
   the `deny.toml` exception. Let the PR's jobs run.
7. Fix what they find in this PR, each fix with its input kept in
   `fuzz-regressions/`. A fix of more than about 30 lines goes in a bug
   ticket of its own (the `write-ticket` skill) and its own PR first,
   with the input in that PR's test; this PR waits for it, then keeps
   the input in `fuzz-regressions/` too. Say so in the PR.
8. Show the harness catches a crash: a throwaway commit makes one
   format panic on input that starts with `FUZZME` and adds a file
   `crates/assets/tests/fuzz-regressions/formats/planted` holding
   `FUZZME`, which the job takes as a seed. The PR's fuzz job fails and
   uploads the input (the stable replay test fails too). Revert the
   commit, and link the failed run in the PR description.
9. Write the docs, the ADR, its README row and the skills' lines. Run
   the gates.

Size: if the diff runs well past 600 changed lines, move the pack
target, the script target, the weekly run and the threat model's docs
to a follow-up ticket, and keep the harness, the formats target, the PR job and the
regression folder here.

## Acceptance criteria

- [x] `fuzz (formats)` ran on the PR for 60 seconds and passed (link in
      the PR description).
- [ ] ~~`fuzz (pack)` and `fuzz (script)` ran on the PR and passed.~~
      (not done: moved to 3552)
- [x] The planted panic failed the PR's job and uploaded its input
      (link in the PR description), and the commit that planted it is
      reverted.
- [x] The fuzz registry holds every format of `Formats::standard()`
      (with `png`), the game-registered formats listed above, and
      `Packed<K>` for each kind `pack/tests.rs`'s `every_kind()` bakes
      (unit test comparing kind names and format ids).
- [x] A toy format that panics on some bytes, and a toy whose second
      decode differs from its first, each make the formats driver panic
      (unit tests with `catch_unwind`, on a registry they build).
- [x] `builtin_tests.rs` has no `fixtures()` of its own; its property
      tests use `fuzz::fixtures()`.
- [x] Every file in `crates/assets/tests/fuzz-regressions/` runs through
      its driver in `cargo test --workspace`, on stable.
- [ ] ~~The script's regression folder runs the same way.~~ (not done:
      moved to 3552)
- [ ] ~~`fuzz::script` gives a value or a `ScriptError`, the same twice,
      for a script that hits each of `Limits`' seven limits (unit
      tests).~~ (not done: moved to 3552)
- [x] `fuzz/` is outside the workspace (its own `[workspace]` table),
      with its `Cargo.lock` committed, and nothing in the gates builds
      it.
- [ ] ~~`fuzz.yml` has the weekly `schedule` and `workflow_dispatch`;
      the weekly run differs from the PR run only in its time, `cmin`
      and the saved cache.~~ (not done: moved to 3552)
- [x] cargo-deny over `fuzz/Cargo.toml` passes in the job, with the
      NCSA exception commented in `deny.toml`.
- [x] The ADR is in `docs/adr/` with its row. `docs/formats.md`'s
      *Untrusted files*: moved to 3552.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/assets/src/fuzz.rs`): the registry's coverage; the
  panicking and the nondeterministic toy formats; the formats driver
  runs the three bundle formats a second time inside `fixtures()` and
  no other (toy formats with the ids `font-atlas`, `audio-manifest`,
  `lang-pack` and one more, which record the paths they decode at);
  `fuzz::pack` turns a few hand-written plans into packs that open
  before any change, and hands each opened file to the walk; every
  fixture constant of `builtin_tests.rs` (`PALETTE`, `ATLAS`,
  `MANIFEST`, `SCRIPT`, `MAP`, `FILM`, `PACK_INFO` and the rest) goes
  through the formats driver without a panic.
- Unit (`crates/script/src/fuzz.rs`): one script per limit of
  `Limits` (operations, text bytes, list items, map entries, variables,
  call depth, expression depth), a script that doesn't compile, text
  that isn't UTF-8, and the fixture scripts of
  `crates/script/tests/scripts/`, each through `fuzz::script` without a
  panic.
- Integration: the replays of `fuzz-regressions/`
  (`crates/assets/tests/it/fuzz.rs`, `crates/script/tests/fuzz.rs`).
- CI: the three fuzz jobs on the PR, and the planted panic's failed run.

## Completion notes

**Done.** The fuzz harness and its first target:

- `shuyi-assets` has a `fuzz` feature and `#[doc(hidden)] pub mod fuzz`
  (`crates/assets/src/fuzz.rs`): sample types of its own, `fixtures()`
  (a static table of five files), `registry()` (every standard format
  with every feature that registers one, eight formats of a game's
  types, and the baked format of 19 kinds) and the driver
  `fuzz::formats`, which walks the registry twice (every format alone,
  then the four that read named files inside the fixtures) and panics
  when the two walks differ. The walk is a method on the private `Kind`
  trait (`Kind::walk`, `Formats::walk`, `Outcome`), with a crate-private
  `Formats::kind_ids()` that `Formats`' `Debug` now reads too.
- `builtin_tests.rs`'s `fixtures()` is gone; its `decodes` uses
  `crate::fuzz::fixtures()`, and its `ENGLISH_UI` and `PACK_UI` are
  `fuzz.rs`'s.
- The replay: `crates/assets/tests/it/fuzz.rs` runs every file of
  `crates/assets/tests/fuzz-regressions/formats/` (starting with
  `empty`) through the driver on stable.
- The fuzz crate `fuzz/` (own `[workspace]`, `publish = false`, its lock
  committed) with the target `formats`; `.github/workflows/fuzz.yml`, a
  matrix over the targets on pull requests, gated by `changes.yml`'s new
  `assets` output; the NCSA exception in `deny.toml`; `/fuzz` in
  Dependabot's cargo update.
- `docs/formats.md`'s *Fuzzing* (what runs, how to replay a crash, how a
  format joins the registry), *Never a panic* and *5. Testing it*;
  ADR-0172 (extends ADR-0007 §5) and its rows; the docs map's row; one
  line each in the `work-ticket`, `write-ticket` and `bump-rust` skills.

**Deviations:**

- **Split at the ticket's size line.** The whole ticket came to 1,761
  counted lines. As the *Size* paragraph says, the pack target, the
  script target, the weekly run and the threat model (*Untrusted files*)
  went to a follow-up, 3552 (After MVP, as `docs/decisions.md` of
  2026-11-28 says of a split; 2005 waits for 2020 alone). They were
  written and passing first: this PR's commit
  `a37e4176d7077927216cf92a96de6a13e02b52ce` holds them, and 3552 restores
  them from it. The either-order clauses of 1132, 2005 and 2849 about the
  link to *Untrusted files* now name 3552.
- **The ticket was 38 days old** (written 2026-10-21), and fixed before
  the code: the registry also holds the formats added since
  (`TerrainTilesRon`, `PictureSetRon`, `parts::PartsRon`) and the baked
  `Atlas`, which `every_kind()` gained; `atlas` (a sprite atlas, which
  reads the images of the folder its file names) joined the walk inside
  the fixtures, so it has four formats, and `fixtures()` a whole 2 × 1
  PNG at `sprites/a.png`; the template's files are at
  `templates/**/crates/game/files/**`.
- `fixtures()` is the static table itself (`FIXTURES`, byte literals),
  not built with `bundle::Layer::table` from helpers.
- From 2116 (done): `golden_tests.rs` never took `builtin_tests.rs`'s
  `fixtures()`, so nothing moved there.
- The job runs libFuzzer with `-detect_leaks=0`: an atlas leaks its
  names on purpose, which LeakSanitizer would call a crash; memory stays
  bounded by `-rss_limit_mb`.
- `changes.yml`'s `assets` also counts `deny.toml` and `changes.yml`.
- The `fuzz` module is `#[doc(hidden)]` (outside semver, as `recipient`
  is), and `fuzz` is in `cargo xtask api`'s list for `shuyi-assets`.
- One test more: the `fuzz` feature turns on every feature
  `register_standard` registers a format under, so a format behind a new
  feature can't be left unfuzzed. The two tests that catch a panic are
  ignored on WASI, which has no unwinding (as `bundle.rs`'s are).
- From 2203 (done): its six features, and `sfx` (2225) and `parts`, are
  in `fuzz`'s list; the two `sfx` formats run alone at `a.sfx.ron`.
- 2224, 2230 and 2515 aren't done: their clauses now say what 2020 left
  (`From 2020 (done)`), as do 2293's, 2909's, 3054's and 1140's.
- From 2011 (done): `/fuzz` in `.github/dependabot.yml`. From 2012
  (done): the `bump-rust` skill's *Don'ts* names the fuzz nightly.

**CI:** at 212c471a every check passed. `fuzz (formats)`
(https://github.com/Zafnok/shuyi-engine/actions/runs/46201976896/job/141158023581) ran 15,065 inputs in 61 seconds from 44 seeds, coverage
from 9,043 to 10,861 edges, at most 483 MB resident, and found nothing;
its cargo-deny step passed.

The planted panic: commit `169b30500620ed35a1dc5b63c74a2e1731252583`
made the palette format panic on text starting with `FUZZME` and kept
that input as `fuzz-regressions/formats/planted`. `fuzz (formats)` failed
on it (https://github.com/Zafnok/shuyi-engine/actions/runs/46218201763/job/141207982935): "planted panic", libFuzzer's deadly signal, the
input written as `crash-7bc5ffbb9e2973735e346446085e584bdaf55904` (the
SHA-1 of `FUZZME`) and uploaded as the artifact `fuzz-formats-46218201763`.
The stable replay failed on it too, naming `planted`. The next commit
reverts it.

The first push failed two other checks,
fixed in the PR:

- `test` and `mutants (diff, baseline)`: the sound-parity footprint
  (`tools/sound-parity/footprint.ron`) pins `changes.yml`'s summary echo,
  so `assets` prints on a line of its own;
- `mutants (diff, shard 0)` missed mutants of the sample `terrain` (a
  map test now needs it) and of `fuzz::formats` (now returning how many
  decodes a pass made, which a test checks).

Follow-ups: 3552

No break: every item added is behind the new `fuzz` feature and hidden
from the docs; no public item changed.

Book: none, the fuzz driver is the engine's own CI, hidden from the docs;
no game calls it or sees a format change.

Skills: none, no format, field or rule a game keeps changed: the walk is
crate-private, and `docs/formats.md`'s *Fuzzing* is for engine
developers.

Game: nothing to adopt, the fuzz harness is the engine's own CI, behind
a feature no game turns on (searched the game's code for `fuzz`: only its
ADRs and roadmap mention fuzzing, as a plan of its own).

Nick input: none.
