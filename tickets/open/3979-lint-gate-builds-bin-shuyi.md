---
id: "3979"
title: "The engine lint gate builds `shuyi` with the features the MCP server and xtask build it with, so a push compiles shuyi-cli once"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3979 — The engine lint gate builds `shuyi` once

## Context

Found by the session-memory survey of 2026-12-14 (see 3978's Context).

The `engine lint` step of `gates --fast` runs `cargo run -q -p
shuyi-cli --locked -- lint` (`crates/xtask/src/gates.rs:388`), and so
does CI's lint step (`.github/workflows/ci.yml:233`). The session's MCP
server builds `shuyi` with `cargo run -q --bin shuyi` (`.mcp.json`), and
xtask builds it as a dependency. With `-p`, cargo unifies features over
that one package. With `--bin`, it unifies them over the workspace's
members (the `xtask` alias's comment in `.cargo/config.toml` says this,
ticket 2079). So the two builds differ:

- MEASURED: after a `--bin shuyi` build, `cargo build -p shuyi-cli --bin
  shuyi --locked` rebuilt 36 of 126 units, including `shuyi_core`,
  `shuyi_assets`, `shuyi_ui`, `shuyi_platform` and `shuyi_cli`. It took
  102–119 s, peaked at 1,679 MB of private memory (the `shuyi_cli` rustc
  alone 1.62 GB), and added about 1.4 GB to `target/`.
- A checker compared the two feature sets: the only difference is
  `shuyi-ui` gaining `storage-conformance`, which the lint doesn't use.

Every push that changes a `.rs` file pays this. So does CI's lint step,
which runs after the workspace build in the same job.

**Either order with 4203:** if 4203 is done, the engine lint already runs as `cargo xtask engine-lint` without building `shuyi`, so drop this ticket's lint-step change and keep the MCP server's feature alignment; if not, the lint-step change here stands until 4203 replaces it.

## Nick input

None.

## Scope

**In:**
- `gates.rs:388`: `cargo run -q --bin shuyi --locked -- lint`.
- The two template steps that make a game with `shuyi new`
  (`gates.rs:641` and `:657`): `--bin shuyi` as well.
- `ci.yml:233`: the same.
- The other workflow steps that build or run `-p shuyi-cli` from a
  folder of the workspace (on 2026-12-21: `ci.yml:911` `cargo build`,
  `:1158` `doctor`, `:1165` and `:1422` `new`, `:1941` and `:1958`
  `bench` from `crates/cli/toy`, `agent-eval.yml:140`, which builds
  `-p xtask -p shuyi-cli`, and `binaries.yml:155` the release build). For each one: when its job builds the workspace or `--bin
  shuyi` into the same target too, change it to `--bin shuyi`; when it
  is the job's only build, it may keep `-p`, and goes in the guard's
  list of allowed steps with why. `cargo update -p` and `cargo test -p`
  are not builds of `shuyi` and stay as they are.
- Any comment that quotes the old command (`grep -rn "\-p shuyi-cli"
  --include=*.rs --include=*.yml --include=*.ron --include=*.md .`
  outside `tickets/done`), the root `shuyi.ron` comments included.
- The class guard: a test in `crates/xtask` reads the gate steps (the
  `steps(&[…])` lists of `gates.rs`), `.github/workflows/*.yml`,
  `scripts/git-hooks/*` and `.claude/settings.json`, and fails on a
  `cargo run` or `cargo build` that names `-p shuyi-cli` or the
  `cargo shuyi` alias from the root, naming where. A step that keeps
  `-p` (above) is listed in the test by its workflow, job and step name,
  with why; a listed step that no longer exists fails the test too.

**Out (do not do):**
- The `shuyi` alias in `.cargo/config.toml` keeps `-p shuyi-cli`:
  a member's folder needs it (2079).
- Changing what the lint checks.

## Implementation steps

1. Change the three `gates.rs` steps and `ci.yml:233`; decide each of
   the other workflow steps (*Scope*) and write the decisions in the
   notes.
2. Fix the comments the grep finds.
3. The guard test, beside `gates.rs`'s tests.
4. Measure once: from a warm `cargo build --bin shuyi`, the units the
   lint step compiles before and after (`cargo build --bin shuyi -v`
   then the step with `-v`, counting `Running` lines). Put both counts
   in the notes.

## Acceptance criteria

- [ ] After `cargo build --bin shuyi`, `cargo xtask gates --fast` on a
      change to a `.rs` file compiles no `shuyi-*` unit again for the
      lint (the counts are in the notes).
- [ ] The guard fails on a fixture gate step `cargo run -q -p shuyi-cli
      -- lint` and passes on the repository.
- [ ] CI's lint step passes with `--bin shuyi`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard over fixtures and over the repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
