---
name: bump-rust
description: Move the pinned Rust (rust-toolchain.toml in the root and the templates, and rust-version) to a new stable release, and fix the new lints it brings. Use on a Dependabot PR that moves a rust-toolchain.toml, when cargo xtask check-toolchain fails, or when asked to update Rust.
---

# Move the pinned Rust

The engine builds on one exact stable Rust, written in the root
`rust-toolchain.toml`. The templates' `rust-toolchain.toml` files and
their `rust-version` follow it, and `cargo xtask check-toolchain`
(`crates/xtask/src/toolchain.rs`, ticket 2012) fails when they don't.
The root `rust-version` is not the pin: it is the engine's published
minimum Rust, which trails it (*What `rust-version` promises*, below).

## Who and when

- **the agent moves the pin.** It is a technical choice, so Nick isn't asked.
- **The pin follows each stable.** Dependabot's `rust-toolchain` update
  (`.github/dependabot.yml`) opens a PR once a stable is 14 days old, and
  a session finishes it before the next stable is out (six weeks). The
  new lints then come one release at a time.
- **A bump PR holds nothing else.**
- **The Dependabot PR is the ticket**
  ([ADR-0037](../../../docs/adr/0037-dependency-upkeep-dependabot-a-weekly-advisory-check-workflow-audits-and-bot-work-as-its-own-ticket.md)
  §5): no ticket file to write or move. Work it on the Dependabot branch
  with this skill, not `dependency-upkeep`.
- **On a new minor**, Dependabot's PR fails `check-toolchain` until the
  templates' `rust-version` moves (its rule 3); the root's stays where
  it is.

## The checklist

1. **Move every pin** on the Dependabot branch. Dependabot moved the
   channels. For a new minor (`1.98.x` to `1.99.0`), move `rust-version`
   in `[workspace.package]` of every template's `Cargo.toml.tmpl` that
   has that table. Leave the root `Cargo.toml`'s alone (ADR-0238). A
   point release (`1.98.1` to `1.98.2`) moves only the channels.
   `cargo xtask check-toolchain` passes.
2. **Fix the new lints.** Read the release's notes on
   `blog.rust-lang.org` and clippy's `CHANGELOG.md` for new and newly
   warn-by-default lints. Run clippy and `cargo fmt --all --check` on the
   workspace, and on a game made from each template, as CI's `templates`
   job does (`cargo fmt --all` at the root doesn't reach `templates/`):

   ```bash
   cargo run -p shuyi-cli --locked -- new <template> <folder> --engine-path .
   ```

   Fix every new warning in the code, in this PR. A lint that is wrong for
   one line gets a local `#[allow(clippy::…)]` with a comment saying why,
   as the code already does; never a crate-wide allow (`AGENTS.md`
   rule 6).
3. **Move the `api` job's nightly and tools** (ADR-0038 §3), the consts
   `NIGHTLY`, `SEMVER_CHECKS` and `PUBLIC_API` in
   `crates/xtask/src/api.rs` and their lines in `ci.yml` (a test keeps
   them equal):
   - **for a new minor**, `NIGHTLY` becomes the first nightly of that
     minor whose rustdoc
     JSON format the pinned `cargo-public-api` reads; if none does, move
     `PUBLIC_API` to the release that reads it. A nightly's version is
     in `https://static.rust-lang.org/dist/<date>/channel-rust-nightly.toml`
     (`[pkg.rustc]`), and "reads it" means `cargo xtask api` passes on
     it. Skipping this step leaves the `api` job failing on every PR
     with "rustc X.Y-nightly is not supported" (ticket 2026). The
     nightly must be at least the root `rust-version` (an older one
     refuses the workspace), which the new pin's nightly always is;
   - **when the `api` job fails to read the new stable's rustdoc JSON**,
     move `SEMVER_CHECKS` to the release that reads it.

   `release.yml`'s `cargo-semver-checks` line moves with `SEMVER_CHECKS`
   too (a test keeps them equal).

   Run `cargo xtask api` once with the new pins.
4. **Run the full `cargo xtask gates` on Windows with the GNU host and
   MSYS2**, as Nick's machine builds: the one change where the full run
   is local (`run-gates`, *Before a push*). CI's Windows leg builds with MSVC, so only
   this run checks that the GNU link still works. The no-std build and the
   web build are part of it. A session that can't run on the GNU host says
   so in the PR, and the PR waits for that run.
   Then check the code that reads cargo's own folders, which no
   release note covers, against a real build of the new pin. That code
   is `crates/cli/src/mcp/aside.rs` (the twin moved aside) and
   `crates/cli/src/worktrees/` (`layout.rs`, `seed.rs`, `trim/`). Build a
   game, `start` its MCP session, and then build again while the
   session is running: the build must relink with no "Access is
   denied" and no warning from `move_aside` that a twin is missing. Run
   `cargo xtask trim-targets --dry-run` and check that it names this
   worktree as built. Until ticket 3577 makes this a test, this run is
   the check. Why: Rust 1.100 moved cargo to the build-dir layout and
   broke all three readers without a test failing (3420, 3457, 3461).
5. **Tell the game, for a new minor.** The PR body says: "The game needs
   Rust X.Y at its next pin bump." Write the game ticket that moves the
   game's `rust-toolchain.toml` (and its `rust-version`) in that pin bump,
   as the `work-ticket` skill's §6 says for any change the game must
   follow.
6. **One PR per folder?** If Dependabot opened one PR per folder rather
   than one grouped PR, finish the root's (move the templates' channels
   there too) and close the others with a comment naming it.
7. **Merge on today's main.** Right before merging, if main moved since
   the branch's last CI run, merge main into the branch and wait for CI
   again. A PR merged meanwhile brings code the new lints were never run
   on: main's ruleset doesn't require an up-to-date branch (Nick's
   decision of 2026-11-28), and #83
   (Rust 1.99) merged 23 seconds after #84, whose tests clippy 1.99
   failed on main (ticket 2026).

## What `rust-version` promises

[ADR-0238](../../../docs/adr/0238-the-published-minimum-rust-trails-the-pin.md)
holds the policy. The root `rust-version` is the oldest Rust the
published crates build on, checked by CI's `msrv` job (the `run-gates`
skill's `reference/code.md`), and `check-toolchain` accepts it at or
below the pin (rule 3), with the job present (rule 6). A bump never moves
it. It is raised only when the engine needs a newer language feature,
std API or dependency, to the lowest Rust that gives it, never in a patch
release, with a `Behaviour:` line. The templates' `rust-version` stays
the pin's until ticket 4217.

## Don'ts

- No nightly for the workspace.
- Not the fuzz nightly (`FUZZ_TOOLCHAIN` in `.github/workflows/fuzz.yml`):
  it moves on its own, as its comment there says.
- No other work in the bump PR.
- No `[workspace.lints]` change to pass a new lint. Turning a lint off for
  the whole workspace is a ticket of its own that says why.
