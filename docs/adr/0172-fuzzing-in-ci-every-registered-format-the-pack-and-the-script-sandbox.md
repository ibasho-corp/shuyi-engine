# ADR-0172: Fuzzing in CI: every registered format, the pack and the script sandbox, kept inputs replayed on stable

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 2020 (the harness, the `formats` target, the pull
  request's job and the kept inputs); 3552 (the `pack` and `script`
  targets, the weekly run and the threat model); 2005 (the first release,
  which waits for 2020), 2849 (`SECURITY.md`, which links the threat
  model), 1140 (network messages, a target of their own)
- **Extends:**
  [ADR-0007](0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
  §5 (a decoder never panics and has a fuzz test; registered formats, the
  pack and the script sandbox fuzzed in CI)
- **Governs:** `.github/workflows/fuzz.yml`, `fuzz/`,
  `crates/assets/src/fuzz.rs`, `crates/script/src/fuzz.rs`,
  `docs/formats.md`

## Context

ADR-0007 §5 asks every decoder for "a fuzz test (`cargo fuzz` target or
a property test over random bytes)". Every format took the property
test: `format/builtin_tests.rs` runs proptest's 256 cases per format over
random bytes, bytes after a format's magic and the engine's fixtures with
a few characters changed, and `pack/tests.rs` 64 cases over changed
packs. The shapes are written by hand. Nothing fed the script sandbox
(`shuyi-script`, ADR-0093) random text.

Bytes that aren't the game's own come from more places: run-time layers
(2207: mods, a player's levels), the decoders behind features (2203), a
mod's scripts. Bevy fuzzes `bevy_ecs` in CI with cargo-fuzz; Godot was
told of a heap overflow in its binary resource loader from an untrusted
`.res` file, and called it no security issue. `unsafe` is forbidden in
the engine's crates, so memory corruption can't come from its own
decoders; what is left is a panic, memory or time without bound, two
results from the same bytes, and `unsafe` in a dependency.

cargo-fuzz needs a nightly (its sanitizers), builds libFuzzer with a C++
compiler, and its `libfuzzer-sys` is `(MIT OR Apache-2.0) AND NCSA`.
NCSA is permissive and OSI-approved but not on ADR-0002 §8's list, the
list for what ships. Nick's machine has the GNU toolchain and no MSVC.

## Decision

1. **Registered formats, the pack and the script sandbox are fuzzed in
   CI**, with cargo-fuzz in GitHub Actions (`.github/workflows/fuzz.yml`):
   a job per target (`formats` from 2020; `pack` and `script` from
   3552), 60 seconds each on a pull request that changes what the
   targets build (`changes.yml`'s `assets`), and 15 minutes each on a
   weekly run that also minimizes the corpus and caches it for the next
   runs (3552). Each input may take 10 seconds, 2 GiB of resident memory and one
   allocation of 512 MiB (eight times a PNG's pixels at
   `image::MAX_SIDE`); more is a crash. The build keeps debug assertions
   and overflow checks. LeakSanitizer is off: the engine leaks a few
   names on purpose (an atlas's), and memory is bounded anyway. The
   property tests stay required: they run on stable, everywhere.
2. **The drivers are ordinary Rust in the crates**, behind a `fuzz`
   feature each: `shuyi_assets::fuzz::formats`, and from 3552
   `shuyi_assets::fuzz::pack` and `shuyi_script::fuzz::script`, hidden
   from the docs (the engine's own,
   outside semver). In the crate, they reach its private parts (the
   registry's kinds, the pack's checksum) without making them public;
   on stable, the gates lint and test them, as each crate's
   dev-dependency on itself turns the feature on. Each makes its pass
   twice and panics when the two differ, so two results from the same
   bytes are a crash.
3. **Every input goes through every format.** The `formats` driver walks
   the whole registry (the standard formats with every feature that
   registers one, a game's formats with sample types of the module's own,
   and the baked format of every kind the pack bakes), each format alone,
   then the formats that read the files a file names inside a fixed
   bundle of fixtures. No byte selects a format: slower per input, but a
   seed is a plain file, and a kept input reaches the same format after
   another is registered, where an index into the registry would move.
   A format joins with no fuzz code of its own (`docs/formats.md`,
   *Fuzzing*).
4. **The fuzz crate lives outside the workspace** (`fuzz/`, its own
   `[workspace]`, its `Cargo.lock` committed, `publish = false`), on a
   dated nightly set once in the workflow (`FUZZ_TOOLCHAIN`), in CI only,
   on Linux. It moves on its own, when it stops building or cargo-fuzz
   needs a newer one, never with the stable pin. cargo-fuzz is a tool the
   job installs (`--locked`, a pinned version), not a dependency. The job
   formats the crate and runs cargo-deny over it, which the workspace's
   own gates never see.
5. **Kept inputs are replayed on stable.** A crash becomes a bug ticket;
   its fix's PR keeps the input in `crates/assets/tests/fuzz-regressions/
   <target>/` or `crates/script/tests/fuzz-regressions/`, which
   `cargo test --workspace` runs through the drivers on every platform,
   wasm32 included, and the job takes as seeds.
6. **libFuzzer's NCSA license is an exception** in `deny.toml`, for
   `libfuzzer-sys` alone: the fuzz crate never ships, and NCSA permits
   commercial use. ADR-0002 §8's list is unchanged.
7. **The threat model** is `docs/formats.md`'s *Untrusted files* (3552):
   what is untrusted, what is promised and what isn't, and what is read
   but not fuzzed here.

## Consequences

- A header that asks for a huge allocation, nesting that overflows the
  stack, a slow path, or a decode that answers twice differently is found
  by coverage, not by a hand-written shape.
- An agent that registers a format gets it fuzzed: a standard format at
  once, a game's or a baked kind by one line, which the module's test
  asks for.
- Every input runs through some sixty formats, twice: the job tests
  fewer inputs a second than a target per format would.
- The nightly is a second toolchain to keep; it moves rarely, by hand.
- An overflow that only a 32-bit `usize` reaches is not found by the
  job, which runs on 64-bit Linux; the replays run on wasm32.
- The backend's decoders (macroquad's, quad-snd's) are read but not
  fuzzed here; the threat model names them.
- Until 3552 lands, only the formats are fuzzed, on pull requests alone,
  each run starting from the seeds.

## Alternatives considered

- **OSS-Fuzz or ClusterFuzzLite.** More hours, but another service, its
  own project files and its reports outside the repository. Plain
  cargo-fuzz in Actions, as Bevy does, is enough for now.
- **A target per format, or a selector byte.** Faster per input, but a
  new format needs fuzz code or moves every kept input's format.
- **The fuzz crate in the workspace.** Every gate would build a nightly,
  sanitized, C++-linking crate, on Windows too.
- **Drivers in the fuzz crate.** They would need the registry's kinds
  and the pack's checksum public, and nothing would lint or test them
  on stable.
- **Property tests only.** They stay; they explore only the shapes
  written by hand.
