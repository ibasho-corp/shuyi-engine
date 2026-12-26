---
id: "2297"
title: "The codecs and the sound rules hold up: the JPEG XL workaround is tracked and its pixels pinned, the codec property test is reproducible, the engine writes no CRLF, and the voice limit counts every copy"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 2297 — The codecs and the sound rules hold up

## Context

The retro of PRs #489–#680 (2026-11-28) found four small loose ends in
the formats and the sound rules. Each was checked against `main` at
`b5f697ce`; where the retro was wrong, this says so.

**(a) The JPEG XL workaround has no way out, and its notes are wrong
twice.** #657 (2285) refuses a JPEG XL whose sections end past 4 GiB
by walking the codestream before `jxl-oxide` reads it
(`crates/assets/src/image/codecs.rs`, the `sections` module, about lines
382–470), with four of `jxl-oxide`'s own crates named in
`crates/assets/Cargo.toml` (about lines 89–97: `jxl-bitstream`,
`jxl-coding`, `jxl-color`, `jxl-oxide-common`). The comment there says
they go "once a release of jxl-frame refuses such a file itself", and
Dependabot moves the `jxl-*` crates as one group (`.github/dependabot.yml`,
the `jxl` group). But nothing checks a new `jxl-frame`: the
`dependency-upkeep` skill's Dependabot steps name the `backend` group's
workaround (miniquad's `WM_DROPFILES`) and not this one, so the walk
stays for ever. Also:

- 2285's completion notes say a `[patch.crates-io]` was no use because
  "`shuyi-app` turns `jpeg-xl` on for every game". It doesn't: the only
  `shuyi-app` line that names `jpeg-xl` is in `[dev-dependencies]`
  (`crates/app/Cargo.toml`, about line 154), for its own tests. A game
  turns the feature on itself. (The reason still holds: a patch applies
  only to the workspace that declares it.) The retro's ticket PR
  corrected that note in `tickets/done/2285-jpeg-xl-sizes-past-32-bits-panic-on-wasm32.md`; nothing is left of it
  here.
- The decoders' comment in `crates/assets/Cargo.toml` (about line 83)
  says "no SIMD (`x86`, `neon`)". That is `zune-jpeg`'s features.
  `jxl-render` 0.12.4 has no SIMD feature: it picks AVX2 with FMA, SSE4.1
  or NEON at run time (`is_x86_feature_detected!`,
  `is_aarch64_feature_detected!` in `src/vardct/` and `src/filter/impls/`).
- So a lossy JPEG XL can decode to other pixels on another CPU
  ([ADR-0007](../../docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
  §5 asks a lossy float decoder to prove it doesn't, with a fixture).
  `docs/formats.md` (*The same pixels everywhere*, about line 578)
  already says so, and its one lossy fixture (`picture.jxl`, `cjxl -d
  1.0`) is pinned in `tests/golden/formats.ron` and passes on the `test`
  job's three runners (x64 Linux and Windows, ARM64 macOS) and on
  wasm32 (`determinism`). What no place says is what a game does about
  it: the rule for a game that needs exact pixels.

**(b) The codec property test draws a random seed.**
`no_bytes_panic_a_codec` (`crates/assets/src/format/builtin_tests.rs`,
about line 1475), and every other test of that `proptest!` block (line
1435: images, sounds, RON sidecars, story, map, terrain tiles, picture
sets, language packs), runs on proptest's default `RngSeed::Random`. So
the cases differ on every run, and a failure lands on whatever PR runs
next: the JPEG XL overflow 2285 fixed was found five days after #537
merged, on #642's `determinism` job, which changed nothing near it. A
fixed seed already exists in the workspace
(`crates/core/src/tick/bytes/tests.rs`, about line 133,
`RngSeed::Fixed(2612)`). 2285's Out said not to pin the seed, "it is
meant to keep finding new inputs": that search belongs in 2020's fuzz
job, which runs off the PR path, keeps each crash input as a regression
test and runs every registered format, 2203's included.

**(c) Nothing checks that the engine writes LF.** #598 (2279) fixed
`shuyi sfx --out` writing CRLF on Windows after the fact: RON's
`PrettyConfig` ends its lines with `\r\n` on Windows by default (`ron`
0.12.3, `src/ser/mod.rs`, about line 392). Seven writers set
`.new_line("\n")` (`sfx::to_text`, `font_atlas`, `crash`, `session`,
`storage::bundle`, `reveal::commitment`, `reveal::kit`). Four still
don't, and write CRLF on Windows today:

- `PlayerKeys::to_ron` (`crates/ui/src/input/bindings.rs`, about line
  494): the player's key bindings;
- `Profiles::to_ron` (`crates/ui/src/profiles.rs`, about line 236);
- `Answers::to_ron` (`crates/cli/src/template.rs`, about line 191):
  a new game's `answers.ron`;
- `ledger::text` (`crates/cli/src/export/recipient/ledger.rs`, about
  line 108): `recipients.ron`.

RON reads `\r\n` as whitespace, so every such file still loads. But a
file written on Windows has other bytes than one written on Linux, and a
game's diff, hash or signature sees it.

**(d) The voice limit and unknown lengths.** The retro said `max_voices`
counts only copies with a known length
(`crates/platform/src/audio/cues.rs`, about lines 285–293 and 322–323).
That is how `Cues` works, and its module doc says so ("one whose length
is unknown ends at once, so it never holds a copy or a voice"). But
the manifest's check already refuses that case for a manifest read from
its file: `from_source` refuses a cue counted by `max_copies` or
`max_voices` whose file it can't measure
(`crates/assets/src/audio.rs`, about lines 1142–1146, from #627/2378;
test `a_counted_cue_whose_file_cant_be_measured_is_refused_at_its_line`).
The gap left is a manifest built in code: `AudioManifest::measure_sounds`
(about line 153) leaves a file it can't measure as `None` without a
word, and a manifest never measured has no lengths at all, so every copy
of it escapes both caps.

"Count a copy until the backend says it ended" is not the way: the cue
rules are decided once, before the device, "so every backend plays the
same" ([ADR-0139](../../docs/adr/0139-cue-rules-decided-once-in-app-before-every-backend.md),
the module doc of `cues.rs`). Counting by the device's word would make
what plays depend on the backend.

**The game** (pinned at engine `230080db`): `gh search code --repo
Zafnok/visions-of-shuyi` finds no `jxl`, `JpegXl` or `jpeg-xl` (2285
searched the first two), no `measure_sounds`, no `no_bytes_panic`;
`max_voices` only in its `docs/engine/pins.md` and its open ticket 1241,
which reads the manifest from its file. Its `to_ron` hits are its own
settings and tests, not the four writers above. Nothing in it changes.

## Nick input

None.

## Scope

**In:**

- **(a) The JPEG XL way out and its pixels:**
  - a test that reaches the `jxl-frame` bug directly: the regression
    input `jpeg_xl_past_4_gib` (`format/codec_tests.rs`) handed straight
    to `jxl_oxide::JxlImage` with no walk first, `#[ignore]` with a
    reason saying it traps wasm32 until `jxl-frame` adds with a check.
    Run with `--ignored` on wasm32, it says whether the walk is still
    needed;
  - `.claude/skills/dependency-upkeep/SKILL.md`, step 2's list: a
    bullet for the `jxl` group beside the `backend` one: when
    `jxl-frame` moves, run that test on wasm32 (`cargo test --target
    wasm32-wasip1 -p shuyi-assets --lib -- --ignored <its name>`, the
    `run-gates` skill's *Golden tables* section says how to install the
    target and wasmtime). If it returns an error instead of trapping,
    remove the walk (`sections_fit` and its module), the four crates in
    `crates/assets/Cargo.toml` and their row in `docs/formats.md`, keep
    the regression test through `JpegXl`, and supersede nothing (no ADR
    names the walk). Then `pwsh -File scripts/sync-agent-skills.ps1`;
  - the decoders' comment in `crates/assets/Cargo.toml` says which
    crates the "no SIMD" holds for, and that `jxl-oxide` picks its SIMD
    at run time;
  - **lossless where pixels must be exact, written down:** the rule for
    a game, in `docs/formats.md`'s *The same pixels everywhere* and in
    the skill pack's `skills/shuyi-import-art/SKILL.md`, whose table of
    what is read (about line 40) names only `.png` for a picture and no
    JPEG XL: its picture row gains the formats behind features and this
    rule. A lossy JPEG XL may round a pixel apart on
    another CPU, so a picture whose pixels a game's rules read, or that a
    capture or a golden test compares across machines, is a lossless
    JPEG XL, a PNG or a QOI. Lossy JPEG XL is fine for what is only
    looked at. A short ADR (the `write-adr` skill) refines ADR-0007 §5:
    the fixture proves the decoder on its fixture, not on every picture,
    for a decoder that picks its SIMD at run time; ADR-0007's row in
    `docs/adr/README.md` says it is refined by the new ADR.
- **(b) A reproducible property test:** the `proptest!` block of
  `builtin_tests.rs` gets `#![proptest_config(ProptestConfig { rng_seed:
  RngSeed::Fixed(<a number>), ..ProptestConfig::default() })]`, as
  `tick/bytes/tests.rs` has, and a comment: the cases are the same on
  every run, so a failure is the PR's own; random search is 2020's fuzz
  job. The 256 cases a test stay. Run the block once on wasm32 and
  natively with the seed before pushing (a seed that fails today is a
  bug to fix or a ticket to write, never a seed to swap).
  2020 is done (#685): its fuzz job searches these formats at random
  already. Point the comment at
  `crates/assets/tests/fuzz-regressions/formats/`, where a crash it
  finds is kept, and add a line to 2020's ADR that the property tests
  run on a fixed seed. The pack's and the script's weekly fuzzing is
  3552's, which this doesn't touch.
- **(c) LF everywhere, and a check of it:**
  - one test helper, `shuyi_assets::golden::assert_lf(what: &str, text:
    &str)`, under the existing `golden` feature (test support the other
    crates already turn on in their `[dev-dependencies]`): it panics
    naming `what` and the first `\r`'s line when `text` has one;
  - the four writers above set `.new_line("\n")`;
  - a test of each engine writer that writes text a person or a tool
    keeps, through `assert_lf`: the four above and the seven that are
    right today (`sfx::to_text`, the font atlas's `.ron`,
    `CrashReport::to_text`, `SessionRecord::to_ron`, `SaveBundle`'s
    text, the reveal commitment and kit's manifest), each on a value with
    more than one line. The test job runs on `windows-latest`, where
    RON's default is CRLF, so a writer that forgets fails there;
  - `cargo test` of `shuyi-cli`, `shuyi-ui` and `shuyi-platform` turns
    on `shuyi-assets/golden` in their `[dev-dependencies]` where it
    isn't yet;
  - **the signed ledger:** before changing `ledger::text`, read how
    `recipients.ron` is signed and checked (`crates/cli/src/export/recipient/`).
    If the signature covers the file's bytes, a ledger written on
    Windows before keeps its bytes until it is next written, and the
    check must still pass on it: a test with a CRLF ledger says so.
  - **Either order with 2218:** if 2218 is done, its `Encode` writers'
    output goes through `assert_lf` in their round-trip tests. If not,
    nothing to do here (2218 runs each writer it adds through
    `assert_lf`).
- **(d) Unknown lengths in a manifest built in code:**
  - `AudioManifest::unmeasured_counted(&self) -> Vec<(&str, &str)>`:
    each cue (its id) and file whose length is unknown while the cue is
    counted (its `max_copies` is set, or the manifest's `max_voices`),
    in the manifest's order. Additive: no break;
  - `measure_sounds`' doc and `Cues`' module doc say that such a copy is
    never counted, and that a manifest built in code calls
    `measure_sounds` and then `unmeasured_counted` to refuse it as
    `from_source` does;
  - `from_source` keeps its refusal, and its text stays: `unmeasured_counted`
    is not used there (that check knows the files left out of the
    build, which a built manifest doesn't).
- No public item changes but the one added. `Behaviour:` lines:
  shuyi-ui (`PlayerKeys::to_ron`, `Profiles::to_ron`) and shuyi-cli
  (`answers.ron`, `recipients.ron`) write LF on Windows too.

**Out (do not do):**

- Counting a copy by the backend's word that it ended (*Context*, (d)).
- Removing the JPEG XL walk now: only once a `jxl-frame` release passes
  the ignored test.
- More lossy JPEG XL fixtures: one more lossy picture proves no more
  than one, for a decoder that picks its SIMD at run time; the rule for
  exact pixels is what a game needs.
- A local patch of `jxl-frame` (2285 says why), and any PR or issue
  upstream (`AGENTS.md` rule 12).
- Fixed seeds for the other property tests of the workspace: only this
  block's failures have landed on unrelated PRs. A ticket of its own if
  another does.
- The fuzz job itself: 2020's.
- `serde_json`'s writers: they write `\n` on every platform.

**Estimated size:** about 900 lines (code 200, tests 450, docs 250).

## Implementation steps

1. (b) first, since it is one block: add the config and the comment,
   run the block natively and on wasm32 with the seed, and note the
   seed's run in the PR.
2. (a): the ignored test, the `dependency-upkeep` bullet and the sync
   script, the `Cargo.toml` comment, `docs/formats.md`, the skill pack's
   line, the ADR and its row.
3. (c): `assert_lf` in `crates/assets/src/golden.rs` (or the module
   the `golden` feature holds), the four `.new_line("\n")`s, the tests of
   the eleven writers, the ledger's check first.
4. (d): `unmeasured_counted`, its tests, the two docs.
5. The `Behaviour:` lines in the completion notes; `docs/formats.md` and
   the book where they name what a writer writes.

## Acceptance criteria

- [x] The ignored JPEG XL test traps (or panics) on wasm32 with today's
      `jxl-frame` 0.13.3, run by hand once with `--ignored`, and the PR
      says so; it is skipped in a normal run.
- [x] The `dependency-upkeep` skill's step 2 names the `jxl` group, the
      test and what to remove; `pwsh -File scripts/sync-agent-skills.ps1
      -Check` passes.
- [x] `docs/formats.md` and the skill pack say which pictures must be
      lossless, and the new ADR refines ADR-0007 §5.
- [x] Two runs of `cargo test -p shuyi-assets --lib builtin_tests`
      draw the same cases (checked by hand once: a test that panics on a
      case it draws fails on the same case twice; then removed).
- [ ] ~~On Windows, `assert_lf` fails `PlayerKeys::to_ron` without its
      `.new_line("\n")` (checked once by hand, or seen on the
      `windows-latest` test job before the fix), and passes with it.~~
      (not done: 3575 pinned every RON writer to LF and clippy refuses
      the others; see the notes)
- [ ] ~~Each of the eleven writers has a test through `assert_lf`.~~
      (not done: 3575's guard covers the class at compile time; see the
      notes)
- [x] A ledger written with CRLF still checks (if its signature covers
      its bytes).
- [x] `unmeasured_counted` lists a counted cue's unmeasured file, not an
      uncounted cue's, and not a measured one.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] The `run-gates` skill's fast gates pass, and the touched crates' clippy and tests; CI runs the rest.

## Tests required

- Unit: `assert_lf` on LF text (passes), CRLF text and a lone `\r`
  (each fails naming the line); each writer's output through it;
  `unmeasured_counted` with `max_copies`, with `max_voices`, with
  neither, and after `measure_sounds` finds a file it can't measure.
- Unit (ignored): `jxl-oxide` on the regression input with no walk.
- Property: the `builtin_tests.rs` block on its fixed seed.

## Completion notes

- **(b)** The `proptest!` block of `format/builtin_tests.rs` runs on
  `RngSeed::Fixed(2297)`, with a comment pointing at the fuzz job
  (ADR-0172) and `crates/assets/tests/fuzz-regressions/formats/`. The 256
  cases a test stay. The block passed on the seed natively (Windows, GNU)
  and on wasm32 (`wasm32-wasip1` under wasmtime), 39 tests each. Checked
  by hand that two runs draw the same cases: a temporary test in the
  block that printed each case and failed on one drew the identical 202
  cases in two runs; then removed. Deviation: the ticket asked for a line
  in ADR-0172, but an accepted ADR is never rewritten (review): the
  fixed seed is written in `docs/formats.md`'s *Fuzzing* and in the
  block's comment instead.
- **(a)** `jxl_oxide_alone_refuses_sections_past_4_gib` (`format/codec_tests.rs`,
  `#[ignore]` with its reason) hands `jpeg_xl_past_4_gib` to `jxl-oxide`
  with no walk, and asks `try_init` (where `JpegXlInfo` reads a size) to
  return an error. Run with `--ignored` with `jxl-frame` 0.13.3, it fails
  on both: on wasm32 it traps (`wasm trap: unreachable`, in
  `jxl_frame::data::toc::Toc::parse`, from `try_init`), and natively
  `try_init` accepts the file, since only rendering finds its sections
  missing. So the walk goes only when both refuse it there, and the file
  is still refused alike on every target (deviation, from review: the
  ticket's "an error instead of trapping" on wasm32 alone would have let
  `JpegXlInfo` read the file natively). The
  `dependency-upkeep` skill's step 2 has a `jxl` group bullet beside the
  `backend` one: the command, and what to remove when it passes; loaders
  synced. The decoders' comment in `crates/assets/Cargo.toml` says the
  "no SIMD" is zune-jpeg's, and that `jxl-render` picks AVX2 with FMA,
  SSE4.1 or NEON as it runs. **Lossless where pixels must be exact**
  (modular lossless JPEG XL, PNG or QOI; a JPEG transcoded to JPEG XL is
  VarDCT, so not exact, and the source must be sRGB, since the decoder asks for sRGB: from review) is
  in `docs/formats.md`'s *The same pixels everywhere* and in
  `shuyi-import-art`'s picture row (which now names the feature-gated
  formats), and is ADR-0181, which amends ADR-0007 §5 (ADR-0007's
  status line and its index row say so).
- **(c) Deviation: done by 3575 before this ticket ran.** 3575 (merged
  after this ticket was written) put every RON writer of the workspace,
  the four CRLF ones included, on `shuyi_assets::ron::pretty_config()`
  and `shuyi_assets::ron::to_string_pretty`, which pins `\n` whatever the
  config says, and `clippy.toml`'s `disallowed-methods` refuses `ron`'s
  own pretty writers and `PrettyConfig::new` everywhere else. The four
  writers already have LF tests. That guard covers the whole class at
  compile time, so `shuyi_assets::golden::assert_lf` and the eleven
  per-writer tests were left out: they would test again what no writer
  can now bypass, and no crate's `[dev-dependencies]` changed. What was
  left was the signed ledger: `check` verifies `recipients.ron`'s bytes
  as they are, so a ledger signed with CRLF lines before 3575 still
  verifies. `a_ledger_signed_with_crlf_lines_still_reads_and_verifies`
  says so, and that it is saved back as LF and verifies again. 2218's
  "either order" clause, which named `assert_lf`, now says what holds.
- **(d)** `AudioManifest::unmeasured_counted(&self) -> Vec<(&str, &str)>`
  lists each counted cue's (by `max_copies`, or every cue under
  `max_voices`) id and file whose length is unknown, in the manifest's
  order. `measure_sounds`' doc, `Cues`' module doc and `docs/formats.md`
  say that such a copy is never counted and that a manifest built in
  code calls `measure_sounds`, then `unmeasured_counted`. `from_source`
  and its text are unchanged. Tests: with `max_copies`, with
  `max_voices`, with neither, never measured, and after `measure_sounds`
  can't measure a file.
- The game (pinned at `230080db`): `gh search code --repo
  Zafnok/visions-of-shuyi measure_sounds` finds nothing; `jxl` only its
  `docs/engine/pins.md`. Nothing in it changes.
- The ADR was written as ADR-0176 and is ADR-0181: after merging `main`,
  open PRs #733 and #737 held 0176, and then #733 took 0180.
- Outside this ticket: `main` failed the ticket lint after a merge race.
  2224 (#738) merged with its four "moved to 3804" criteria ticked,
  while the lint now asks for an unticked box. Every push was refused
  on it, so this PR unticks those four boxes and changes nothing else
  in 2224. No ticket: four characters, and the lint is the guard.
- Gates: `cargo xtask gates --fast`; `cargo clippy -p shuyi-assets -p
  shuyi-cli -p shuyi-platform --all-targets --all-features -D warnings`;
  `cargo test -p shuyi-assets -p shuyi-platform`, `cargo test -p
  shuyi-cli --lib`.

No break: one public method added (`AudioManifest::unmeasured_counted`).
No behaviour change: the LF writers of the ticket's (c) changed in 3575, which has their `Behaviour:` lines; nothing else a game sees changes.
Book: none, the book's sound chapter (`saves-and-settings.md`) covers a manifest read from its file, which the check refuses already; a manifest built in code is in `docs/formats.md` and the method's doc.
Skills: `shuyi-import-art`'s picture row names the feature-gated picture formats and the rule for exact pixels.
Follow-ups: none
