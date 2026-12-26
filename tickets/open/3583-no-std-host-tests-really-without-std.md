---
id: "3583"
title: The no-std gate's host tests run without std
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3583 — The no-std gate's host tests run without std

## Context

The `no-std` gate (ADR-0008 §5, `crates/xtask/src/gates.rs`, CI's
`no-std` job) ends with the crates' tests "without `std` on the host":

```text
CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-sound -p shuyi-procgen -p shuyi-ecs --no-default-features --locked --no-fail-fast
```

They don't run without `std`. One cargo run resolves the six packages'
features together, and `shuyi-platform`'s dev-dependencies
(`crates/platform/Cargo.toml`) turn `std` on twice: the one on itself
names `link`, which is `["std", "dep:serde_json"]`, and the one on
`shuyi-assets` names `flac`, which is `["std", "dep:claxon"]`.
`shuyi-platform/std` turns on `shuyi-ui/std` and `shuyi-core/std`. When
the line held the first four crates, `cargo tree -p shuyi-core -p shuyi-ui -p
shuyi-platform -p shuyi-sound --no-default-features -e
features,normal,dev -i shuyi-ui` showed `shuyi-ui feature "std"` from
`shuyi-platform feature "std"`, from `shuyi-platform feature "link"`.

So a test of `shuyi-ui` or `shuyi-core` that needs `std` passes the gate
unnoticed. One already does: `cargo test -p shuyi-ui
--no-default-features --no-run` fails on `main` (found by 3520, checked
on `b5f697ce`), because `crates/ui/src/frame/raster/card/tests.rs` names
`Vec`, `vec!` and `String` without the crate's `alloc` prelude
(`use crate::prelude::*`). `shuyi-core`'s may hide the same.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

Amended 2026-12-22 (audit): the line runs six crates now, and three runs
grouped by what needs `std` replace one run per crate.

## Nick input

None.

## Scope

**In:**
- The gate's host test becomes three runs, in the gate and in CI's job, so
  no package's dev-dependencies turn `std` on for a crate that has to be
  tested without it:
  - `-p shuyi-core -p shuyi-sound -p shuyi-procgen -p shuyi-ecs`. By their
    manifests no dev-dependency of the four turns on `std`; check it with
    `cargo tree` first, and move out a crate that does;
  - `-p shuyi-ui`;
  - `-p shuyi-platform`.
- `shuyi-ui`'s own run still builds `shuyi-assets` and `shuyi-core` with
  `std`: its dev-dependency on `shuyi-assets` names `png` and
  `parse-count`, and both turn on `shuyi-assets/std`, which turns on
  `shuyi-core/std`. That run tests `shuyi-ui`'s own code without `std`;
  the first run tests the core without it. The gate's comment and the
  `run-gates` skill say so.
- `shuyi-platform`'s own run has `std` whatever the flags say, from `link`
  and from `flac`. It stays as it is, and the gate's comment says so:
  moving the `link` tests alone would not change it.
- Every test that the run without `std` then fails to build is fixed:
  `frame/raster/card/tests.rs` imports `crate::prelude::*`, and any
  other the run finds; a test that truly needs `std` gets
  `#[cfg(feature = "std")]` (as the `run-gates` skill says).
- The gates test that the no-std host tests deny warnings
  (`the_no_std_host_test_denies_warnings_without_rustflags`) holds for
  each of the new lines: its `assert_eq!(tests.len(), 1)`
  (`gates.rs:1690`) changes.
- The `run-gates` skill's *no-std* block matches the gate's lines.

**Out (do not do):**
- Changing which features each crate's dev-dependencies name: they keep
  the kits' and the toy's tests running (ADR-0173).
- Warnings from `crate::float` imports that a test build doesn't use
  (the test harness links `std`, whose float methods win): fix one only
  if the run's `CARGO_BUILD_WARNINGS=deny` fails on it.

**Estimated size:** about 150 lines (code 40, tests 70, docs 40).

## Implementation steps

1. Run `cargo test -p shuyi-ui --no-default-features --no-run`, then the
   same for the four crates of the first run together, and list what
   fails.
2. Fix each failing test file (the prelude import, or a `std` gate).
3. Replace the gate's one test line with the three in
   `crates/xtask/src/gates.rs`, and the same in `.github/workflows/ci.yml`
   (`no-std` job, *The tests without std*).
4. Update the gates test for the new lines and the `run-gates` skill.

## Acceptance criteria

- [ ] `CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-ui --no-default-features --locked` builds and passes.
- [ ] The same for `shuyi-core`, `shuyi-sound`, `shuyi-procgen` and
      `shuyi-ecs` in one run.
- [ ] The gate and CI's job run the same three lines.
- [ ] `cargo tree -p shuyi-ui --no-default-features -e features,normal,dev -i shuyi-ui` shows no `std` feature of `shuyi-ui`.
- [ ] `cargo tree -p shuyi-core -p shuyi-sound -p shuyi-procgen -p shuyi-ecs --no-default-features -e features,normal,dev -i shuyi-core` shows no `std` feature of `shuyi-core`.
- [ ] The gates test passes with the new lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`xtask`): the no-std gate's host test lines deny warnings, and
  `shuyi-ui` and `shuyi-platform` each have a line of their own.
- Integration: the three runs, on the host.

## Completion notes
