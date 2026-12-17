# ADR-0238: The published minimum Rust trails the pin, checked by CI's `msrv` job

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related tickets:** 3511, 2012, 2005, 4217
- **Extends:** ADR-0108 (a raise of the minimum Rust is a `Behaviour:` line)
- **Governs:** `Cargo.toml`, `rust-toolchain.toml`, `crates/xtask/src/toolchain.rs`, `.github/workflows/ci.yml`, `.claude/skills/bump-rust/`

## Context

The engine builds on one exact stable Rust, the pin in
`rust-toolchain.toml` (1.100.0 today). Until this ADR the root
`Cargo.toml`'s `rust-version`, the minimum Rust cargo shows a game, was
the same number: `cargo xtask check-toolchain` (ticket 2012) failed any
other, and the `bump-rust` skill moved both on every new minor. So the
minimum Rust a game needed was whatever came out a few weeks before. A
game on a distribution's Rust, or another studio's CI image, got
"requires rustc 1.100" on its first build, and after the first release
each six-week bump would have raised the minimum again. Nick asked for
few version bumps after the MVP ([decision of
2026-11-14](../decisions.md#2026-11-14-no-run-of-breaking-versions-after-the-mvp)).

What the engine needs is far below the pin. The newest `rust-version` of
a locked dependency is 1.89 (`nanomp3` 0.2.0), and edition 2024 needs
1.85. The engine's own code was the limit, and nothing checked it: no CI
job built on any Rust but the pin.

Cargo's resolver 3, the default for a game on edition 2024 (as the
templates' games are) and available from Rust 1.84, prefers the
dependency releases whose `rust-version` fits the Rust doing the build.
The game's resolver decides this, not the engine's. A game on an older
Rust then gets an older engine release that fits, when one matches the
game's version requirement; when none does, cargo picks a newer one and
the build fails with an error naming the Rust it needs.

Measured on 2026-12-16 (ticket 3511), `cargo +1.NN check --workspace
--exclude xtask --locked --features shuyi-app/capture,hello-grid/capture`
from the pin down to pin minus 4:

- **1.98** passes with no change to the code.
- **1.97** fails on `Option::map_or_default` and `Result::map_or_default`
  (stable in 1.98): 91 calls, which the Rust 1.100 bump's clippy wrote
  from `.map(f).unwrap_or_default()`. Writing them back is about 400
  changed lines after `rustfmt`, past the ticket's bound of about 150 for
  one release lower, so the value stops at 1.98.
- **1.96** would also need `u64::bit_width` (stable in 1.97) gone, one
  call in `shuyi-core`'s rollout bots.

`xtask` is left out of the check: it is the repository's own tool, never
published, and the Shuyi Crew release it pins declares `rust-version =
"1.100"`. It builds on the pin only.

## Decision

1. **The pin follows each stable**, as before: Dependabot proposes it and
   the `bump-rust` skill moves it, for development and its lints.
2. **The root `rust-version` is the oldest Rust the published crates
   build on, checked by CI's `msrv` job.** It is set no further back than
   four releases (about six months) below the pin on the day it is set.
   Today it is **1.98**, two below the pin, for the reason above.
3. **A `bump-rust` PR leaves the root `rust-version` alone.** It moves
   the channels and the templates' `rust-version` only.
4. **It is raised only when a language feature, a std API or a dependency
   the engine needs requires it**, to the lowest Rust that gives it. A
   raise never goes in a patch release. It comes with a `Behaviour:` line
   (ADR-0108), not a `Breaking:` line: no game's code changes, and a game
   whose resolver is version-aware (resolver 3, above) keeps resolving an
   older engine release that fits its Rust, as long as its version
   requirement admits one. A game that pins the new release exactly, or
   resolves without the fallback, gets cargo's error naming the Rust it
   needs: the line tells it before it moves.
5. **The templates' `rust-version` stays equal to the pin.** A new game
   builds on its pinned Rust, the engine's. Ticket 4217 sets the
   templates' to the root's, so a game needs only the engine's minimum.

**The `msrv` job** in `.github/workflows/ci.yml` runs when the code
changes (the `code` output of `changes.yml`, as the clippy job does: the
examples and the book's snippets are members too).
It reads `rust-version` from the root `Cargo.toml` at run time (no second
copy of the number), installs it with `rustup toolchain install <X.Y>
--profile minimal`, and runs `cargo +<X.Y> check --workspace --exclude
xtask --locked` with the clippy job's `--features`. It checks the host
build only: wasm32 and the no-std targets keep building on the pin in
their own jobs. It is in `ci-result`'s `needs`, and a `ci_only` row of
`crates/xtask/src/gates.rs`.

**`cargo xtask check-toolchain`'s rules** change:

- rule 3 accepts a root `rust-version` at or below the pin's `X.Y`
  (above still fails), and still wants a template's equal to it;
- a new rule 6 fails a root `rust-version` below the pin when `ci.yml`
  has no `msrv` job, naming this ADR.

Clippy reads `rust-version`, so its `incompatible_msrv` lint on the pin
names any std API newer than the minimum the code starts to use: the
clippy job keeps the code within it between two runs of the `msrv` job.

## Consequences

- A game on Rust 1.98 or later builds the engine. After the first
  release the minimum moves only when the engine needs something, not
  every six weeks.
- CI holds a second Rust: one more job of about three minutes on a PR
  that changes code.
- A std API newer than the minimum fails clippy on the pin, and a
  language feature newer than it fails the `msrv` job. The fix is the
  older form, or a raise under point 4.
- `xtask` declares the workspace's `rust-version` (rule 4) though it
  needs the pin. Nothing reads that, as it is never published.
- `bump-rust` no longer meets a failing rule 3 on a new minor for the
  root; the templates' still fail it until they move.

## Alternatives considered

- **Keep `rust-version` equal to the pin.** Simple, but it raises the
  minimum every six weeks and refuses every game a few weeks behind.
- **A fixed lag of N releases, moved with each bump.** It raises the
  minimum as often as the pin moves, only later; the point is to raise
  it only for a need.
- **Going to 1.96 now.** About 400 lines of rewritten calls for two
  releases more of reach, against the ticket's bound; a later ticket can
  still lower it when the code is touched anyway.
- **Writing the number twice (in `ci.yml` as well).** Two copies drift;
  the job reads `Cargo.toml` instead.
- **Checking every feature combination (`cargo hack`).** Many builds for
  little: the features don't change which Rust the code needs.
