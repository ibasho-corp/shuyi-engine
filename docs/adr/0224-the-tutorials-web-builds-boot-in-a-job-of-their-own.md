# ADR-0224: The tutorial's web builds boot in a job of their own, each leg building its steps in one folder

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 3502
- **Amends:** ADR-0053 §5 (the tutorial's steps boot in `web-tutorial`, not `web-render`); ADR-0117 (the copies' web builds boot in `web-tutorial`)
- **Governs:** `.github/workflows/ci.yml`

## Context

- CI's `web-render` job (ADR-0053 §5) booted every example's web build,
  and since the book's project (2803) and its exercises (2828, ADR-0117)
  every step of it too: `cargo xtask exercises --copy`, then `cargo
  shuyi web --release` in each copy, `target/exercises/<step>/`, and
  `check.py boot`.
- Those ten builds took most of the job. Run 49443265461 (`main`,
  2026-12-15): `web-render` 22 minutes 20 seconds, of which the
  tutorial's loop 11 minutes 47 seconds and its copy 37 seconds; each
  step compiled for about 50 seconds. Ticket 3502 measured 583 to 761
  seconds for the loop on 8 PR runs of 2026-11-17, and 15.7 minutes on a
  cold run (PR #860).
- Each step built every dependency again (`serde_core`, …,
  `macroquad`, every engine crate), though the ten shared
  `CARGO_TARGET_DIR`. A release web build remaps the workspace's root to
  the package's name through `CARGO_ENCODED_RUSTFLAGS`
  (`crates/cli/src/export/paths.rs`, `crates/cli/src/web.rs`), so each
  folder gave other flags, and the flags are part of every unit's hash
  (as 2079 found for `RUSTFLAGS`).
- `coverage` waits for `web-render` (`needs: [changes, web-render]`) for
  the shell's JS coverage, which the tutorial's boots don't add to.
  So the loop held the run's critical path: `web-render` then `coverage`,
  about 45 minutes in that run.
- Every step is the package `box-pusher` at the same depth, and cargo
  took one copy's build for another's when their files carried the same
  times, twice (2822, 2836).

## Decision

1. **A job of its own,** `web-tutorial`, beside `web-render`, with the
   same setup (the checker and Chromium) and the same
   `needs`/`if:` (`changes`, `code`). It is in `ci-result`'s `needs`,
   and its gate in `crates/xtask/src/gates.rs` is CI-only. `web-render`
   keeps the rest of ADR-0053 §5.
2. **Two legs, every other step:** the leg's number picks the step
   folders of `target/exercises/` in order (`sed -n "${LEG}~2p"`), so a
   new step joins a leg with no list to keep. Each step still builds
   with `--release`, from its copy with its exercises' checks, and boots
   with `check.py boot`; a step that fails to build or boot is named and
   fails its leg after the leg's other steps ran.
3. **One folder a leg:** each step is copied into
   `target/web-tutorial/box-pusher` (three folders down, as a step is,
   so its path dependencies resolve) and built there, so the flags are
   the same for every step and the dependencies and the engine build
   once a leg. Against 2822 and 2836's trap, each step is a fresh copy
   (every file newer than the last build) and the last step's build of
   `box-pusher` is cleaned first (`cargo clean -p box-pusher --release
   --target wasm32-unknown-unknown`). The page moves out to
   `target/web/tutorial-<step>/` and boots from there.

## Consequences

- `coverage` starts when `web-render`'s remaining steps end, about 12
  minutes sooner, and the run's critical path is shorter by as much.
- Two more runners, each with about a minute and a half of setup, and
  the copy built once a leg.
- The build of a step in CI is no longer in the folder `pages.yml`
  builds it in; the build itself is the same (`--release`, the copy's
  code and lock), and only the remapped root's folder differs.

## Alternatives considered

- **The loop in one folder, kept in `web-render`:** about a minute for
  the first step and half a minute each after it, so `coverage` would
  still wait about five minutes for it.
- **Moving the loop into the `exercises` job,** which makes the copies
  anyway: that job would gain Chromium and a wasm32 release build, and
  its debug builds share nothing with them.
- **A `codegen-units` of its own for each step** (`exercises::own_build`):
  it changes the release build the steps ship, and it would give each
  step's units their own hash again for the one package only, which a
  clean of that package already does.
- **Changing `shuyi web`'s remap** so that it names no folder: the
  remap keeps the build machine's paths out of a shipped game, and a
  game builds from one folder, so only this loop paid for it.
