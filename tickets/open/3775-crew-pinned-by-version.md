---
id: "3775"
title: "Once Shuyi Crew ships versions, the engine pins it by a version in crates/xtask/Cargo.toml, and the revision pin goes"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3772", "crew#0005"]
nick_input: none
completed:
---

# 3775 — The engine pins Shuyi Crew by a version

## Context

Nick, on 2026-12-12 (`docs/decisions.md`, *the engine pins Shuyi Crew
by revision until it ships versions*): "pinned rev bandaid for now and
versions in cargo toml later". ADR-0214 §3 records it: until Shuyi Crew
publishes versions, the engine pins one of its commits
(`shuyi-crew.rev`) and runs the program `cargo xtask crew` installs
from it, with no Cargo edge (3772); once it ships versions on crates.io
(crew#0005, `shuyi-crew` and `shuyi-crew-plan` at `0.1.0`), the pin is a
version requirement in `crates/xtask/Cargo.toml`.

`cargo xtask check-siblings` (3771) fails every `Cargo.toml` of the
workspace that names `shuyi-crew`, `shuyi-crew-plan` or `shuyi-work`,
`crates/xtask/Cargo.toml` included, while the pin is a revision.

## Nick input

None.

## Scope

**In:**
- **The dependency**: `crates/xtask/Cargo.toml` depends on Shuyi Crew's
  released crates by version, `default-features = false` and only what
  the engine's tools use (rule 13 doesn't apply: `xtask` ships in no
  game). Whether `xtask` calls Shuyi Crew's library or builds and runs
  its program from the locked version is this ticket's to decide, from
  what Shuyi Crew's `0.1.0` offers; an ADR if it sets a pattern.
- **Its audit**: `cargo deny check` passes with Shuyi Crew's dependency
  tree (licenses per ADR-0002 §8), and `tools/layers.ron` gains what
  `cargo xtask check-layers` asks for.
- **The revision pin goes**: `shuyi-crew.rev`, `cargo xtask crew`'s
  install from a revision, and what 3772 built around them move to the
  version: CI's `crew` job, the watcher (`crew-watch.yml` compares Shuyi
  Crew's newest release with the locked version), the ledger
  (`docs/crew-pins.md`, its sections headed by versions) and the
  `Crew pin:` PR's form. Projects that read `shuyi-crew.rev` (the game,
  3772's *Scope*) read the version instead: a `Breaking:` line.
  **From 3772 (done):** the pieces are `crates/xtask/src/crew.rs` (the
  pin's reader, the install, `--check` against cargo's `.crates.toml`)
  and `crew/ledger.rs` (`crew-pin --check`); `scripts/crew-watch.sh`,
  which `crew-watch.yml` runs; CI's `crew` job (its cache keyed by
  `shuyi-crew.rev`) and `crew-status` job (it reads the pinned commit
  from `shuyi-crew.rev`); and `PrKind::CrewPin` in
  `crates/xtask/src/tickets/pr.rs`, whose title names two 8-hex commits,
  read by `api.rs`, `pr_size.rs` and `docs_rules.rs`.
- **The guard**: `check-siblings` lets `crates/xtask/Cargo.toml` alone
  name Shuyi Crew's packages; every other manifest, the root's
  included, still fails. Its tests change to match.
- **The docs**: ADR-0214's §3 holds as written; `AGENTS.md`'s *Sibling
  repositories* and *Environment* say the pin is a version.

**Out (do not do):**
- Publishing Shuyi Crew: crew#0005.
- Anything a game gets from the engine: it never depends on Shuyi Crew
  (ADR-0214 §2).

**Estimated size:** about 700 lines (code 300, tests 200, workflows and
docs 200).

**Split:** past 1,000 lines, split off the watcher and the ledger's move
to versions into a new ticket.

## Implementation steps

1. Read Shuyi Crew's `0.1.0` (its crates, features and licenses); decide
   library or program.
2. The dependency, `cargo deny`, the layers.
3. The guard and its tests.
4. 3772's pieces moved from the revision to the version.
5. `AGENTS.md`, `docs/crew-pins.md`.

## Acceptance criteria

- [ ] `crates/xtask/Cargo.toml` names a released Shuyi Crew version, the
      lock file holds it, and `cargo deny check` passes.
- [ ] `shuyi-crew.rev` is gone, and CI's `crew` job runs the locked
      version.
- [ ] `check-siblings` passes a Shuyi Crew dependency in
      `crates/xtask/Cargo.toml` and fails one in any other manifest
      (tests).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-siblings` on a fixture tree, the dependency in `xtask`'s
  manifest passing and in another crate's and the root's failing.
- CI: the `crew` job on the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
