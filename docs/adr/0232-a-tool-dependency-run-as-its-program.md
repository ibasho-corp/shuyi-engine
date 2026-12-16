# ADR-0232: A tool the engine's development runs is a dependency of `xtask` built from the engine's lock, pinned to one release

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 3775 (this), 3772 (the revision pin it replaces),
  3973 (ids reserved through the pinned program)
- **Extends:** ADR-0214 §3 (how the version pin runs, and what reads it)
- **Governs:** `crates/xtask/Cargo.toml`, `crates/xtask/src/crew.rs`,
  `crates/xtask/src/crew/`, `crates/xtask/src/siblings.rs`,
  `scripts/crew-watch.sh`, `.github/workflows/crew-watch.yml`,
  `docs/crew-pins.md`

## Context

ADR-0214 §3 said that once Shuyi Crew ships versions, the pin is a
version requirement in `crates/xtask/Cargo.toml`: the lock holds the
release, `cargo deny` reads its tree, and a pin move is a PR. It left
open how `xtask` uses it. Shuyi Crew's first release, `0.1.0`
(crew#0005), publishes two crates: `shuyi-crew-plan`, the pure planner,
and `shuyi-crew`, a library and the program `shuyi-crew`. The engine
runs the program (CI's `crew` job: `items`, `footprint`, `conflicts`,
`plan`), and so do the tickets that wait on Shuyi Crew (3776 to 3780,
3973). The library is the program's inside: its commands are parsed and
run in `main.rs`, which the library doesn't export, and `0.1.0` promises
nothing about it.

Cargo builds a dependency's program in the workspace that depends on it:
`cargo build -p shuyi-crew --bin shuyi-crew` compiles `shuyi-crew` and its
tree from the workspace's `Cargo.lock` (tried on `0.1.0`, 2026-12-15).
`cargo install` of the same release would build it from the lock its
`.crate` carries, which `cargo deny` in the engine never reads.

Rust 1.100's cargo warns of a dependency the crate never names
(`cargo::unused_dependencies`), as rustc's `unused_crate_dependencies`
does, and `cargo machete` fails one.

## Decision

**1. The dependency.** `crates/xtask/Cargo.toml` depends on `shuyi-crew`
by one release, required exactly: `shuyi-crew = { version = "=0.1.0",
default-features = false }`. The exact requirement makes the manifest the
pin: neither `cargo update` nor Dependabot can move it, and Dependabot's
cargo entry ignores `shuyi-crew` and `shuyi-crew-plan`. `xtask` names the
crate once, `use shuyi_crew as _;` in `crates/xtask/src/crew.rs`, with a
comment: it calls nothing of the library. That says the dependency is
used, for its program, rather than turning a lint off.

**2. The program is built from the engine's lock.** `cargo xtask crew`
runs `cargo build --locked -p shuyi-crew --bin shuyi-crew` and prints the
program's path (`<target>/debug/shuyi-crew`), so the program that runs is
the tree `cargo deny check` read, and `--locked` fails a lock that
doesn't hold the manifest's release. `cargo xtask crew --check` builds
nothing: the program's `--version` must be `shuyi-crew <pin>`. Nothing is
installed, and no cache of its own is kept: CI's build cache holds it with
the rest of the workspace.

**3. Where the pin is read.** The version is the one `xtask`'s manifest
requires and `Cargo.lock` holds (its `[[package]]` named `shuyi-crew`,
from crates.io), and `cargo xtask crew-pin --check` fails when the two
differ. Shell readers with no Rust (`scripts/crew-watch.sh`, CI's
`crew-status` job) read the lock. Shuyi Crew's tag for a release is
`v<version>`: the watcher compares the locked tag with the newest
release, and `crew-status` sets its status on the tag's commit. Projects
that pin the engine read the same lock entry: its place and form are a
promise (`docs/crew-pins.md`).

**4. The guard.** `cargo xtask check-siblings` lets
`crates/xtask/Cargo.toml` alone name `shuyi-crew` and `shuyi-crew-plan`,
and there only as one release from crates.io required exactly (no `git`,
`path`, `registry` or `workspace`, in any table of dependencies,
under its name or a `package =` rename). Every other manifest naming them
fails, the root's included. `shuyi-work`, ADR-0187's package, fails in
every manifest.

**5. The ledger** names releases: a section's pins are versions
(`0.1.0`), and the sections from before the first release keep their 8
hex digits. A pin PR is titled `Crew pin: <from version> → <to version>`
and changes the manifest, the lock and the ledger.

The pattern holds for any other program the engine's development runs
and a game never gets: a dependency of `xtask`, one release required
exactly, built from the engine's lock by `cargo xtask`, the library named
once with `as _` when nothing of it is called.

## Consequences

- Shuyi Crew's tree is in `Cargo.lock` and audited by `cargo deny`: its
  licenses are MIT OR Apache-2.0, and its dependencies the engine didn't
  have (`ctrlc`, `sysinfo`, `ntapi`, `serde_path_to_error`) pass ADR-0002
  §8. Adding it raised `serde`, `sha2` and `libc` by patch releases in the
  engine's lock, which games don't read.
- `xtask` builds Shuyi Crew's library with itself: a minute or two once,
  then nothing. `-p shuyi-crew` resolves features for that package alone,
  so the program's build compiles a few shared crates a second time, once.
- A pin move is a manifest line and the lock, in one PR with its ledger
  section; a release Shuyi Crew ships without the engine is no change here
  until that PR.
- A clone runs `cargo xtask crew` and nothing else: no install folder, no
  `.crates.toml` record to compare.

## Alternatives considered

- **Call the library instead of the program.** `0.1.0`'s library is the
  program's inside, with no promise about it, and the commands the engine
  runs live in `main.rs`, which it doesn't export. The program is the
  promised interface (`docs/shuyi-crew-ron.md`).
- **`cargo install --locked shuyi-crew --version =0.1.0`.** It builds from
  the lock inside the `.crate`, not the engine's, so `cargo deny` would
  audit one tree and the engine would run another. It also needs an
  install folder and a record of what's in it, which 3772 had to check.
- **A caret requirement (`0.1`).** `cargo update` and Dependabot would
  move the release without a ledger section, and the manifest would no
  longer say what runs.
- **Cargo's artifact dependencies (`artifact = "bin"`).** Unstable
  (`-Z bindeps`); the engine builds on stable Rust.
- **Turn the unused-dependency lint off for `xtask`, or list the crate in
  `cargo machete`'s ignores.** That hides a lint for every dependency of
  the crate, or keeps a second list; `use … as _` says it at the one place
  the crate is named.
