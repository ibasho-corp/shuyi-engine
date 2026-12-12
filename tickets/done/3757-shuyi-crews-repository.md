---
id: "3757"
title: "Shuyi Crew's repository exists in Ibasho's organization, Nick's like the engine, MIT OR Apache-2.0, with a light process, a seed that builds, the studio mod's folder and its own first tickets"
type: infra
milestone: "Engine: studio"
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: setup
completed: 2026-12-11
---

# 3757 — Shuyi Crew's repository exists, with a light process and its first tickets

## Context

Nick decided on 2026-12-03 (`docs/decisions.md`, *the orchestrator and
the studio's mod leave the engine, as Shuyi Crew and Shuyi Studio*):
one new repository for now, `ibasho-corp/shuyi-crew`, holding the
orchestrator (Shuyi Crew) and the harness mod (Shuyi Studio, in
`studio/`, which gets its own repository later). "Ibasho corp org, with
readme / IP assignment / license like Shuyi Engine (given to me the
individual)", MIT OR Apache-2.0, public, free.

3756 records the placement in an ADR and guards the engine; 3758 moves
the studio's tickets there. This ticket makes the repository they move
into, so it can run in parallel with 3756.

What "low friction" means here (the design review of 2026-12-03): Shuyi
Crew gets the engine's habits that cost nothing (tickets, one ticket =
one branch = one PR, licenses, fmt, clippy, tests, cargo-deny) and none
of its heavy gates (no Sonar, mutants, coverage, docs map or API gate
until one of its own tickets shows the need).

## Nick input

**Setup** (about two minutes, before the agent starts):

1. Open `https://github.com/organizations/ibasho-corp/repositories/new`.
2. Repository name: `shuyi-crew`. Description: "Shuyi Crew: run many
   agent sessions on one repository's tickets at once, and Shuyi
   Studio, the mod that makes a harness its one pane." Choose
   **Public**. Leave "Add a README", ".gitignore" and "license" all
   unticked (the agent's first commit adds them).
3. Click **Create repository**, and tell the session it's done.
4. Optional, to hold the crate names: when the agent has prepared the
   `0.0.0` placeholder crates `shuyi-crew` and `shuyi-crew-plan` (as
   for earlier names), publish them with your publish-new token.

## Scope

**In** (all in `ibasho-corp/shuyi-crew`, pushed as its first commit
straight to `main`, which is empty; later changes there go by PR):
- `LICENSE-MIT` (Copyright (c) 2026 Nick Wentz) and `LICENSE-APACHE`,
  copied from the engine.
- `README.md`: what Shuyi Crew and Shuyi Studio are (one paragraph
  each, from the decision), its status (nothing works yet), the
  license part, and *Who owns it* and *The name* as in the engine's
  `README.md` (Nick's personally, hosted in Ibasho Corp.'s organization
  for convenience only; "Shuyi" isn't covered by the licenses).
- `AGENTS.md` and a `CLAUDE.md` that imports it, short:
  - one ticket = one branch = one PR; no unticketed work; parked stays
    parked; Nick decides the product; the agent decides the technical;
  - **it knows no game and no engine:** no dependency on any engine
    crate, no parsing of `shuyi.ron`, Rust or asset files; a project is
    reached only through the commands its config names;
  - its state lives under `refs/shuyi-crew/*` and
    `<git common dir>/shuyi-crew/`, never under `refs/shuyi/*` or
    `<git common dir>/shuyi/` (the engine's);
  - **Shuyi Studio fails open:** in a repository without Shuyi Crew's
    config file, every hook of the mod exits 0 and does nothing, so a
    broken mod can never stall a session on another project;
  - the engine's rules 7 (licenses), 11 (no bare `@word` on GitHub),
    12 (no PRs or issues on other people's projects) and 14 (a fixed
    problem stays fixed) carry over word for word;
  - ids: its own tickets are `0001` and up; the tickets moved from the
    engine keep their 37xx numbers; an engine ticket is
    `engine#NNNN`, the game's `game#NNNN`. An `engine#` id may be a
    blocker here; a `crew#` id is never one in the engine.
- `tickets/README.md`, `tickets/TEMPLATE.md` (the engine's frontmatter
  and sections, the engine-only boxes removed), `tickets/open/`,
  `tickets/done/`, and two short skills of its own in `.claude/skills/`:
  `work-ticket` and `write-ticket`, a page each. The seed's
  `work-ticket` is the working selection until 0001 and the planner
  exist, so it holds blocked work itself: its first step picks only a
  ticket whose every `blocked_by` id is done, and an `engine#NNNN` is
  done when the engine's `main` has it in `tickets/done/` (`gh api
  repos/ibasho-corp/shuyi-engine/contents/tickets/done --jq
  '.[].name'`); unable to check, it doesn't start the ticket.
- A Cargo workspace with the engine's pinned Rust (`rust-toolchain.toml`,
  the same version) and two crates that build and test:
  - `crates/shuyi-crew-plan`: the pure planner's crate, empty but for
    its crate docs (pure: no I/O, no clock, no floats, as ADR-0187 §2),
    and that purity checked from the start, by the compiler where it
    can be (the moved tickets' checks lean on it, 3758):
    - `#![no_std]` with `extern crate alloc`, so `std::fs`, `std::net`,
      `std::process`, `std::env` and `std::time` don't exist in it;
    - `#![deny(clippy::float_arithmetic)]` in its `src/lib.rs`, which
      catches float arithmetic whose type is inferred;
    - `f32` and `f64` in `disallowed-types` of a `clippy.toml` beside
      it, which catches a float written as a type;
    - a test of its own (`crates/shuyi-crew-plan/tests/no_floats.rs`)
      that reads every file of its `src/` and fails on a float literal
      (`1.5`, `1e3`, `2f64`) or an `f32`/`f64` token outside comments,
      which catches a float whose type is inferred and never used in
      arithmetic (`let w = 1.5; w > 1.0`);
    - CI builds it for a target without `std` (as the engine's no-std
      build does), so a `std` dependency can't bring the clock back;
  - `crates/shuyi-crew`: the program, printing its version and `--help`.
- `studio/README.md`: what Shuyi Studio will be, that its research is
  3721 (moved here by 3758), and that it fails open.
- The config file's name and first schema, as a page in `docs/`:
  `shuyi-crew.ron` at a project's root, naming the commands that list
  items, a footprint, conflicts, doubts, a new id, and the checks to
  run before landing. Its example is the engine's profile, with the
  engine's real commands today (`cargo xtask tickets footprint {id}
  --json`, `cargo xtask tickets conflicts {ids} --json`, `cargo xtask
  tickets doubt`, `cargo xtask next-id ticket {block}`, `cargo xtask
  gates --fast`). Nothing reads it yet.
- CI (`.github/workflows/ci.yml`, actions pinned by hash as in the
  engine): fmt, clippy, tests, and `cargo deny` with the engine's
  license allow-list and a ban on every crate of the engine (the
  workspace's `shuyi`, `shuyi-*` crate names from
  `ibasho-corp/shuyi-engine`'s `Cargo.toml` members, listed by name).
- Its first tickets, in its own `0001` block (written in its
  `tickets/open/`, each in the engine's ticket form):
  - **0001** a ticket lint of its own (frontmatter, `blocked_by` ids
    known; `engine#` ids checked against the engine's open and done
    tickets on GitHub, a warning when offline);
  - **0002** Shuyi Crew reads `shuyi-crew.ron` and runs its commands,
    with a nightly scheduled CI job that plans the engine's `main`
    through the engine's profile, red only in Shuyi Crew's CI;
  - **0003** the run's agent cap, the lower of the user's agent count
    and what the machine can build at once (the cap half of engine
    3733);
  - **0004** Parked: Shuyi Studio moves from `studio/` to its own
    repository, `ibasho-corp/shuyi-studio`, when its release cadence or
    its contributors pull apart from Shuyi Crew's (Nick's "later would
    like to see them get their own repos");
  - **0005** the first release on crates.io.
  The moved tickets (3758) then come in on top of these.

**Out (do not do):**
- Anything in the engine repository but this ticket's own move to
  `done/`: the ADR, the lint and the guard are 3756; moving the
  tickets is 3758.
- The planner, the journal or any working command: those are the moved
  tickets (3701 onward), worked in Shuyi Crew's repository.
- The engine's heavy gates in Shuyi Crew's CI.
- A Claude Code plugin manifest or hooks for the mod: 3721's research
  comes first.
- Listing the mod in anyone else's plugin marketplace (rule 12).
- Creating the repository on Nick's behalf: Nick creates it (*Nick
  input*).

## Implementation steps

1. Wait for Nick's "done", then check `gh api
   repos/ibasho-corp/shuyi-crew --jq '.visibility, .size'` says
   `public` and `0`.
2. Build the seed in a scratch folder outside this repository (the
   session's scratchpad), from the *In* list. Copy the license files
   and the toolchain file from the engine; write the rest.
3. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test` and `cargo deny check` pass in the seed.
4. Commit as Nick's git user, push to `main` of
   `ibasho-corp/shuyi-crew`, and wait for its CI to pass.
5. Prepare the `0.0.0` placeholder crates (the engine's process for a
   held name) and hand them to Nick, if he wants the names held.
6. In the engine: move this ticket to `done/` with completion notes
   naming the seed commit's hash.

## Acceptance criteria

- [x] `ibasho-corp/shuyi-crew` is public, and its `main` holds both
      license files, the README with *Who owns it* naming Nick, and
      `AGENTS.md` with the rules in *In*.
- [x] Its CI's first run on `main` passes (link in the completion
      notes).
- [x] `cargo deny check` fails in a scratch copy where
      `crates/shuyi-crew/Cargo.toml` depends on `shuyi-core`
      (command and output in the completion notes), so the ban holds.
- [x] Its `tickets/open/` holds 0001–0005, and 0004 is parked.
- [x] In scratch copies of `shuyi-crew-plan`, each of these fails:
      `std::time::Instant::now()` and `std::fs::read("x")` (no `std`:
      a build error), `let x = 1.5; x * 2.0` (clippy's
      `float_arithmetic`), a field of type `f64` (clippy's
      `disallowed-types`), and `let w = 1.5; w > 1.0` (the `no_floats`
      test). Output in the completion notes.
- [x] `docs/` holds the `shuyi-crew.ron` page with the engine's
      profile as its example, using commands that exist in the engine
      today.
- [x] The engine's `cargo xtask gates --fast` still passes on this
      ticket's PR (only the ticket moves).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- In Shuyi Crew: each crate has one test that runs (the program's
  `--help` exits 0), so CI's test step tests something.
- In Shuyi Crew: the `cargo deny` ban, checked by hand once (above).

## Completion notes

Nick created `ibasho-corp/shuyi-crew` (public, empty), and the seed is
its first commit on `main`,
[`b787de4`](https://github.com/ibasho-corp/shuyi-crew/commit/b787de46e6d713338f5b72b392e31b1174998f47)
(as Nick's git user, 30 files): both licenses, the README (*Status*,
*License*, *Who owns it* naming Nick, *The name*), `AGENTS.md` with the
rules of *In* and `CLAUDE.md` importing it, `tickets/` (README,
TEMPLATE, `open/0001`–`0005`, `done/`), the `work-ticket` and
`write-ticket` skills, the workspace on Rust 1.100.0, `studio/README.md`,
`docs/shuyi-crew-ron.md`, `deny.toml` and CI. Its first CI run on `main`
passed: <https://github.com/ibasho-corp/shuyi-crew/actions/runs/48924230692> (lint with fmt and cargo-deny, clippy, test on Windows, Linux and macOS, no-std).

- **The planner's purity**, each fault appended to a scratch copy's
  `crates/shuyi-crew-plan/src/lib.rs`:

  ```text
  std::time::Instant::now()  cargo build  error[E0433]: cannot find module or crate `std` in this scope (exit 101)
  std::fs::read("x")         cargo build  error[E0433]: cannot find module or crate `std` in this scope (exit 101)
  let x = 1.5; x * 2.0       cargo clippy -- -D warnings  error: floating-point arithmetic detected (exit 101)
  pub struct Weight { pub w: f64 }  cargo clippy -- -D warnings  error: use of a disallowed type `f64` (exit 101)
  let w = 1.5; w > 1.0       cargo test --test no_floats  lib.rs:29: `1.5`, lib.rs:29: `1.0`; test result: FAILED (exit 101)
  ```

  The `no_floats` scanner has tests of its own: what it finds (`1.5`,
  `1e3`, `2E-4`, `2f64`, `3_f32`, `1.`, an `f64` type) and what it
  leaves (comments, nested block comments, strings and raw strings,
  characters and lifetimes, ranges, `1.max(2)`, tuple fields `x.0.1`,
  hex, binary and integer suffixes, names holding `f64`). CI's `no-std`
  job builds the crate for `thumbv7em-none-eabihf`.
- **The ban**: in a scratch copy whose `crates/shuyi-crew/Cargo.toml`
  has `shuyi-core = { path = "D:/shuyi-engine/crates/core" }`,
  `cargo deny check bans` fails (exit 2):
  `error[banned]: crate 'shuyi-core = 0.1.0' is explicitly banned`,
  `bans FAILED`. The list holds the engine workspace's 18 `shuyi` and
  `shuyi-*` crates by name, read from `cargo metadata` on 2026-12-11.
- **The profile** in `docs/shuyi-crew-ron.md` uses the engine's commands
  of today, each run here first: `tickets ready`, `tickets footprint
  {id} --json`, `tickets conflicts {ids} --json`, `tickets doubt
  --json`, `next-id ticket {block}`, `gates --fast`.
- **Placeholders**: `shuyi-crew` and `shuyi-crew-plan` were free on
  crates.io (404 on 2026-12-11). Their `0.0.0` placeholders, made from
  `shuyi-procgen`'s, pass `cargo publish --dry-run`; they are in this
  session's scratchpad (`placeholders/`) for Nick to publish, as for
  `shuyi-server`.

Deviations:

- **The repository's description** drops Shuyi Studio, Nick's call when
  he created it ("I don't wanna muddy the desc by saying 'and Shuyi
  Studio the mod' bc that won't stay true for long"): "Shuyi Crew: run
  many agent sessions on one repository's tickets at once." He kept one
  repository to start, Studio in `studio/` (decision of 2026-12-03).
  The README still describes both, as true while `studio/` is there;
  0004 changes it when the studio leaves.
- **The rules carried word for word** (7, 11, 12, 14) keep their
  engine numbers in Shuyi Crew's `AGENTS.md`, under *From Shuyi Engine,
  word for word*, with their link made absolute to the engine; Shuyi
  Crew's own rules are 1–9 above them.
- **0002's schema** gained `items` as `tickets ready`'s lines (the
  engine has no JSON form of it); `doubts` uses `--json`, which `tickets
  doubt` takes.
- `deny.toml` sets `unused-allowed-license = "allow"`, to keep the
  engine's whole allow-list without a warning for each one unused.

Coordinated: no peers told; this PR changes only its own ticket's file,
and `tickets conflicts 3757 3756` read them apart on
`registry:contract-version`, not trusted (neither ticket writes it).
Book: none, the engine's API and book are untouched.
Skills: none, no schema, template, format or problem code of the engine
changed.
Shuyi Crew's own tickets 0001–0005 are in its `tickets/open/`, and 3758
moves the studio's tickets there.

Follow-ups: none
