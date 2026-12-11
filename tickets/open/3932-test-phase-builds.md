---
id: "3932"
title: "The tests that build a game share the workspace's test build, so Windows' and macOS' test phases are 40% shorter"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3925"]
nick_input: none
completed:
---

# 3932 — The tests that build a game share the workspace's test build, so Windows' and macOS' test phases are 40% shorter

## Context

3925 moved CI's `test` job to nextest (ADR-0206). On PR #872 the test
phase (nextest's `Summary [` seconds, without the compile) was, against
3925's figures from `cargo test` (Windows 554 s, Linux 312 s, macOS
443 s):

| Leg | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- |
| Windows | 397 s | 499 s | 386 s |
| Linux | 184 s | 169 s | see 3925's notes |
| macOS | 327 s | 130 s | 540 s |

Windows stayed 10–30% shorter, not 40%, and macOS ranged from 71%
shorter (run 2, its compile mostly cached) to 22% longer (run 3, a slow
runner: its compile 771 s, and the hello-grid build below 394 s on 3
cores). Their cores are full: the
summed test time over the cores equals the phase (run 1: 1583 s over 4,
396 s against 397 s). So the phase shortens only if the tests do less
work. On run 1 the largest shares were:

- `shuyi-cli::it`, 533 s: three tests that play hello-grid through
  `shuyi` (`mcp::an_agent_starts_hello_grid_steps_into_the_stage_and_looks_at_it`,
  `preview::a_visitor_plays_hello_grid_in_a_worker_of_its_own`,
  `preview::a_visitor_plays_hello_grid_over_http_as_pictures_and_text`)
  build hello-grid's tools (`cargo build -p hello-grid --example tools
  --features tools`). That build has 22 units whose features differ from
  the workspace's test build (`shuyi`, `shuyi-core`, `shuyi-ui`,
  `shuyi-platform`, `shuyi-assets`, `shuyi-app`, `shuyi-cli`, `syn`,
  `serde_json`, `object`, the `windows` crates, …; compared from
  `--message-format json` of both builds, 2026-12-11), so it compiles
  them and all that sits on them again: about 170 s on Windows, 296 s
  on run 2. 3925's `hello-grid-build` test group already runs the three
  one at a time, so the other two no longer wait holding a thread.
- `shuyi-cli`'s unit tests, 360 s (660 s on run 2's slower runner):
  `export::tests` 65 s, `export::disclosure` 41 s, `export::live_link`
  34 s, `private_assets::tests` 42 s, `refs::tests` 21 s, most of it
  child processes (`cargo`, `git`).
- `xtask`'s unit tests, 186 s: `ids::git_tests` 58 s (git).

## Nick input

None.

## Scope

**In:**
- Measure, for each test that runs `cargo build` (or `cargo run`) in a
  test of `shuyi-cli` and `xtask`, which units it compiles that the
  workspace's test build has with other features.
- Make the in-test builds compile none of the workspace's units again:
  for example the workspace builds the features those builds need
  (`[workspace.dependencies]` features, or a dev-dependency that turns
  them on), or the builds use the units' features as the workspace
  resolves them. A guard: a test that compares the two builds' units
  and fails on a unit built twice.
- Measure each leg's test phase over three runs, beside the table.

**Out (do not do):**
- The compile's cache (3923).
- Bigger runners, splitting the matrix, moving tests elsewhere.

**Estimated size:** about 250 lines (code 100, tests 100, docs 50).

## Implementation steps

1. List the in-test builds and the units each compiles again (`cargo
   build --message-format json`, `"fresh": false` after the workspace's
   `cargo nextest run --no-run`).
2. Make them reuse the workspace's units, and write the guard.
3. Measure three CI runs.

## Acceptance criteria

- [ ] No in-test build of hello-grid's tools compiles a unit the
      workspace's test build has (the guard).
- [ ] Windows' and macOS' test phases are each at least 40% shorter
      than 3925's (554 s and 443 s), over three runs, written in the
      notes.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The guard over the two builds' units.
- CI: three runs, measured.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
