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
CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-sound --no-default-features --locked --no-fail-fast
```

They don't run without `std`. One cargo run resolves the four packages'
features together, and `shuyi-platform`'s dev-dependency on itself
(`crates/platform/Cargo.toml`) names `link`, which is `["std",
"dep:serde_json"]`; `shuyi-platform/std` turns on `shuyi-ui/std` and
`shuyi-core/std`. `cargo tree -p shuyi-core -p shuyi-ui -p
shuyi-platform -p shuyi-sound --no-default-features -e
features,normal,dev -i shuyi-ui` shows `shuyi-ui feature "std"` from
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

## Nick input

None.

## Scope

**In:**
- The gate's host test runs each crate on its own, so no package's
  dev-dependencies turn `std` on for another: one `cargo test -p <crate>
  --no-default-features` per crate, in the gate and in CI's job.
- `shuyi-ui`'s own run still builds `shuyi-assets` and `shuyi-core` with
  `std`: its dev-dependency on `shuyi-assets` names `png` and
  `parse-count`, and both turn on `shuyi-assets/std`, which turns on
  `shuyi-core/std`. That run tests `shuyi-ui`'s own code without `std`;
  `shuyi-core`'s run, whose dev-dependency on `shuyi-assets` names no
  feature that needs `std`, tests the core without it. The gate's comment
  and the `run-gates` skill say so.
- `shuyi-platform`'s own run: its dev-dependency names `link`, which
  needs `std`, so its run has `std` whatever the flags say. Either it
  stays as it is and the gate says so in its comment, or the `link`
  tests move behind `#[cfg(feature = "link")]` and the dev-dependency
  stops naming it; choose the smaller, and say which in the completion
  notes.
- Every test that the run without `std` then fails to build is fixed:
  `frame/raster/card/tests.rs` imports `crate::prelude::*`, and any
  other the run finds; a test that truly needs `std` gets
  `#[cfg(feature = "std")]` (as the `run-gates` skill says).
- The gates test that the no-std host tests deny warnings
  (`the_no_std_host_test_denies_warnings_without_rustflags`) still
  holds, for each of the new lines.
- The `run-gates` skill's *no-std* block matches the gate's lines.

**Out (do not do):**
- Changing which features each crate's dev-dependency on itself names,
  beyond `link` above: they keep the kits' and the toy's tests running
  (ADR-0173).
- Warnings from `crate::float` imports that a test build doesn't use
  (the test harness links `std`, whose float methods win): fix one only
  if the run's `CARGO_BUILD_WARNINGS=deny` fails on it.

**Estimated size:** about 150 lines (code 40, tests 70, docs 40).

## Implementation steps

1. Run `cargo test -p shuyi-ui --no-default-features --no-run`, then the
   same for `shuyi-core` and `shuyi-sound`, and list what fails.
2. Fix each failing test file (the prelude import, or a `std` gate).
3. Replace the gate's one test line with one line per crate in
   `crates/xtask/src/gates.rs`, and the same in `.github/workflows/ci.yml`
   (`no-std` job, *The tests without std*).
4. Settle `shuyi-platform`'s run (Scope).
5. Update the gates test for the new lines and the `run-gates` skill.

## Acceptance criteria

- [ ] `CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-ui --no-default-features --locked` builds and passes.
- [ ] The same for `shuyi-core` and `shuyi-sound`.
- [ ] The gate and CI's job run each crate's tests in a run of its own.
- [ ] `cargo tree -p shuyi-ui --no-default-features -e features,normal,dev -i shuyi-ui` shows no `std` feature of `shuyi-ui`.
- [ ] `cargo tree -p shuyi-core --no-default-features -e features,normal,dev -i shuyi-core` shows no `std` feature of `shuyi-core`.
- [ ] The gates test passes with the new lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`xtask`): the no-std gate's host test lines each name one
  package and deny warnings.
- Integration: each crate's tests without `std`, on the host.

## Completion notes
