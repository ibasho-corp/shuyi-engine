# ADR-0255: Shuyi Crew's pin is a workspace of its own, outside the engine's lock

- **Status:** Accepted
- **Date:** 2026-12-22
- **Related tickets:** 4259 (this), 3775 (the pin in `xtask`), 4214 (the
  light build)
- **Amends:** ADR-0232 §1 (the dependency is `tools/crew`'s, not `xtask`'s); ADR-0232 §2 (the program is built from the pin's own lock); ADR-0232 §3 (the pin is read in `tools/crew/`); ADR-0232 §4 (that manifest alone names the packages, and the engine's lock holds neither)
- **Governs:** `tools/crew/`, `crates/xtask/src/crew.rs`,
  `crates/xtask/src/siblings.rs`, `scripts/crew-watch.sh`,
  `docs/crew-pins.md`

## Context

ADR-0232 made `shuyi-crew` a dependency of `xtask`, so the engine's
`Cargo.lock` held it and `shuyi-crew-plan`. Cargo downloads what a lock
holds, not what a job uses:

- `cargo metadata --all-features` and `cargo fetch` download every crate
  of the lock. `Swatinem/rust-cache` runs the first, with its output
  hidden, whenever a job saves a cache (`src/workspace.ts` at the pinned
  v2.9.3), `cargo deny` runs it on every `lint`, which has no cache, and
  `export.yml` runs the second.
- `cargo metadata` with the default features, which nextest and `cargo
  shuyi` run, downloads what `xtask` depends on.

So nearly every job that found no cache downloaded both crates, though
only the `crew` job runs the program. crates.io counted about 1,400 a
day, 7,900 of each in the six days after 0.2.0: a number that says nothing
about anyone using Shuyi Crew, and reads as if it were inflated on
purpose. Ticket 4259 has the counts by job.

## Decision

1. **The pin is `tools/crew`**, a package with no code and a workspace of
   its own (`[workspace]` in its manifest), as `fuzz/` is. Its
   `Cargo.toml` requires one release exactly, its `Cargo.lock` holds it,
   and its `src/lib.rs` names the crate once (`use shuyi_crew as _;`).
   The engine's workspace depends on nothing of Shuyi Crew's.
2. **`cargo xtask crew`** builds the program with `--manifest-path
   tools/crew/Cargo.toml`, from that lock, into `tools/crew/target/`.
   What reads the pin (`crew-pin --check`, `scripts/crew-watch.sh`, CI's
   `crew-status`) reads it there.
3. **`cargo deny` reads that lock too**, against the root's `deny.toml`:
   in CI's `crew` job, whose cache keeps the crates, in `security.yml`
   and before a release.
4. **The guard:** `cargo xtask check-siblings` fails a manifest other
   than `tools/crew/Cargo.toml` that names the packages, and an engine's
   `Cargo.lock` that holds one, whatever brought it there.

The rest of ADR-0232 stands: one release, required exactly, moved by a
`Crew pin:` PR, or by the PR of a ticket that breaks a command Shuyi Crew
reads, which moves the pin with it (`docs/crew-pins.md`).

## Consequences

- One job downloads Shuyi Crew, and only when `main` holds no cache of
  it; the weekly advisory check and a release's gates do as well.
- The engine's lock loses six packages, and every build of `xtask`
  stops compiling Shuyi Crew's library and `sysinfo`.
- The program shares no build with the engine: a clone's first `cargo
  xtask crew` compiles its whole tree, once a pin.
- Shuyi Crew's dependencies may be at other versions than the engine's.
  `cargo deny` reads both locks.
- `trim-targets` doesn't reach `tools/crew/target/`; it goes with the
  worktree.

## Alternatives considered

- **An optional dependency of `xtask`** — default builds stop fetching
  it, but `--all-features` and `cargo fetch` still do: rust-cache's save,
  `lint` and the exports, most of the downloads.
- **A shared cache of the two crates** that each job restores — a step in
  about forty jobs, one a new job forgets, and `export.yml` is byte-equal
  to a game's, which has no Shuyi Crew.
- **A git dependency on Shuyi Crew's tag** — not counted by crates.io, but
  every one of those jobs clones the repository instead, `deny.toml`
  allows no git source, and ADR-0214 §3 pins a release.
- **The two `.crate` files kept in this repository** — 420 KB of binary
  in its history a release, unpacked into a cache folder whose layout is
  cargo's own.
