---
id: "4251"
title: "CI's test and bench jobs compile nothing twice: the tool builds share the test build's features, and an example's output folder rebuilds nothing"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4251 — CI's test and bench jobs compile nothing twice

## Context

Two of CI's jobs compile the engine a second time, by accident. The
times are from CI run 50916380063.

**One test takes 5 to 7 minutes.**
`the_workspaces_games_build_their_tools_from_its_test_build`
(`crates/cli/tests/it/builds.rs`, 3932) took 311 seconds of the Linux
test phase's 386, 364 of the first Windows leg's 365, and 432 of macOS's
511. It runs `cargo test --workspace --no-run` and expects to find that
build made: "the build exists already, so this only reads it". That
stopped being true with 4236, which made CI's step `cargo nextest run
--workspace --exclude xtask` (`.github/workflows/ci.yml:225`). Only xtask
turns on `serde_json`'s `raw_value` (`crates/xtask/Cargo.toml:24`). So
with xtask in the build, `serde_json` and all that uses it have other
features, and the test compiles the workspace again.

The test can't see it. `units()` returns the units it compiled, and the
test drops that list for its first build.

**`Bench again` compiles `shuyi-cli` for 4 minutes 19 seconds**, with no
source changed. `crates/cli/build.rs` (`examples_text`, line 103) embeds
the text of `examples/` and prints `cargo::rerun-if-changed` for each
folder that `shuyi_embed::walk` entered (`crates/embed/src/lib.rs:146`).
Cargo scans such a folder whole, at every depth. The walk doesn't enter
`dist/`, but `examples/hello-grid/` holds it, so the first bench's report
in `examples/hello-grid/dist/bench/run-1` makes the build script stale.
The same happens to anyone who benches or exports an example here.

**Either order with 3944:** if 3944 is done, its cuts stay and the times below are measured on top of them; if not, 3944 measures its phases again after this ticket.

## Nick input

None.

## Scope

**In:**
- **The same features in both builds.** The games' tool builds unify
  features over every member of the workspace, xtask included, so adding
  `--exclude xtask` to the test alone will probably fail it. Two ways, to
  measure:
  1. xtask stops changing a shared crate's features (it does without
     `raw_value`, or holds that code behind a crate of its own);
  2. CI's step builds `--workspace` and leaves xtask's tests out by a
     nextest filter.

  Take the one with the shorter test job, and say why in the notes.
- **The test sees a second build.** It fails when its first `cargo test
  --no-run` compiled anything, naming the units.
- **`shuyi_embed::walk` watches what it embeds.** A folder goes in
  `Walk::folders` only when no folder under it was skipped whole. For one
  that holds a skipped folder, its files and its clean subfolders are
  watched instead. `crates/cli/build.rs` and `Table` follow.
- The docs of `walk` say what that costs: a new file put directly in such
  a folder is seen at the next build that runs for another reason, and
  the first `dist/` made in a clean folder still causes one rebuild.

**Out (do not do):**
- Making the other tests do less work: 3944.
- The caches: 3965.

**Estimated size:** about 260 lines (code 100, tests 130, docs 30).

## Implementation steps

1. Make the test fail on a compiled unit first, and see it fail with CI's
   command. Then line the features up.
2. `walk`, with its unit tests, then `build.rs` and `Table`.
3. The scratch-crate test, then CI's times.

## Acceptance criteria

- [ ] The guard test takes under 10 seconds on every leg of `ci.yml`'s
      `test` job.
- [ ] `Bench again` compiles nothing (its log on the PR's run).
- [ ] Guard: the test above fails, naming the units, when the workspace's
      test build and CI's step differ in features.
- [ ] Guard: a scratch crate that embeds a folder is built, a file is
      written to its existing `dist/`, and the next build is fresh. A
      file added to a clean folder makes it build again.
- [ ] The notes give the three systems' test phases and the `bench` job's
      time, before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `walk`'s folders with a skipped folder at the first level, two
  levels down, and none.
- Integration: the scratch crate, and the guard test in CI.

## Completion notes

*(Filled in by the session that completes the ticket.)*
