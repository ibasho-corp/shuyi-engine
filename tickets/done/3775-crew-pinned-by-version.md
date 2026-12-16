---
id: "3775"
title: "Once Shuyi Crew ships versions, the engine pins it by a version in crates/xtask/Cargo.toml, and the revision pin goes"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["3772", "crew#0005"]
nick_input: none
completed: 2026-12-15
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

## Open questions

- Q1 [technical] Does `xtask` call Shuyi Crew's library, or build and run its program? | default: the program, built by
  `cargo build --locked -p shuyi-crew --bin shuyi-crew` from the engine's own lock, so what runs is what `cargo deny`
  read; 0.1.0's library is its program's internals (its commands live in `main.rs`) | settled by agent: *Scope*,
  *The dependency*; ADR-0232
- Q2 [technical] A caret requirement (`0.1`) or an exact one (`=0.1.0`)? | default: exact, so the manifest is the pin
  and only a Crew pin PR moves it (Dependabot ignores both packages) | settled by agent: *Scope*, *The dependency*
- Q3 [fact] Where do the shell readers (the watcher, `crew-status`) read the version? | default: `Cargo.lock`'s
  `shuyi-crew` package, which cargo writes | settled by agent: *Scope*, *The revision pin goes*
- Q4 [fact] Does Shuyi Crew 0.1.0 read the engine's profile as it is? | default: yes, and its
  `docs/profiles/shuyi-engine.ron` adds `land` and `context`, which the move takes | settled by doc: Shuyi Crew's
  `docs/shuyi-crew-ron.md` at `v0.1.0`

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
- **The docs**: ADR-0214's §3 holds as written; `docs/crew-pins.md`
  says the pin is a version.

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

- [x] `crates/xtask/Cargo.toml` names a released Shuyi Crew version, the
      lock file holds it, and `cargo deny check` passes.
- [x] `shuyi-crew.rev` is gone, and CI's `crew` job runs the locked
      version.
- [x] `check-siblings` passes a Shuyi Crew dependency in
      `crates/xtask/Cargo.toml` and fails one in any other manifest
      (tests).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-siblings` on a fixture tree, the dependency in `xtask`'s
  manifest passing and in another crate's and the root's failing.
- CI: the `crew` job on the PR.

## Completion notes

Shuyi Crew 0.1.0 (crew#0005) is on crates.io as `shuyi-crew` and
`shuyi-crew-plan`, MIT OR Apache-2.0. The engine now pins it by version.

- **The dependency** (ADR-0232): `crates/xtask/Cargo.toml` requires
  `shuyi-crew = { version = "=0.1.0", default-features = false }`, which
  has no features. 0.1.0's library is the inside of its program, and the
  commands live in its `main.rs`. So `xtask` calls none of the library,
  and `cargo xtask crew` builds the program from the engine's own lock
  (`cargo build --locked -p shuyi-crew --bin shuyi-crew`): what runs is
  the tree `cargo deny` reads. Rust 1.100's cargo warns of a dependency
  never named, so `crew.rs` names it once, `use shuyi_crew as _;`, with
  why. No lint was turned off, and no machete ignore was added. The
  requirement is exact, so the manifest is the pin. Dependabot ignores
  both packages: only a `Crew pin:` PR moves it.
- **Its audit:** `cargo deny --all-features check` passes
  (`advisories ok, bans ok, licenses ok, sources ok`), and
  `check-layers` asks for nothing (`xtask` is no pure crate). Shuyi Crew
  brings `ctrlc`, `sysinfo`, `ntapi` and `serde_path_to_error`. It also
  raises `serde`/`serde_core`/`serde_derive` 1.0.229 → 1.0.230, `sha2`
  0.11.1 → 0.11.3 and `libc` 0.2.189 → 0.2.191 in the engine's lock,
  which games don't read.
- **The revision pin goes:**
  - `shuyi-crew.rev` is deleted. `crew.rs` reads the pin from
    `xtask`'s manifest and `Cargo.lock`, and fails when they differ.
    `crew --check` asks the built program for `--version`; cargo's
    `.crates.toml` is no longer read.
  - CI's `crew` job builds it, with no cache of its own (the build
    cache keeps it). `crew-status` reads the lock and sets its status on
    the commit of tag `v<version>`.
  - `crew-watch.sh` compares the newest release's tag with
    `v<locked version>`; a dry run on 0.1.0 said "nothing to move".
  - The ledger's sections, `Crew pin:` titles and `crew-pin-<to>`
    branches name versions, while older sections keep their 8 hex
    digits. A pin PR changes the manifest, the lock and the ledger.
- **The move itself:** the profile takes `land: (to: PullRequest)` and
  `context.decisions` (`cargo xtask adrs-for {paths}`), as Shuyi Crew's
  `docs/profiles/shuyi-engine.ron` gives them at `v0.1.0`. The ledger's
  section `92715055 → 0.1.0` decides each of the 19 Shuyi Crew PRs:
  crew#0034's id reservations are adopted by 3973, the conductor by
  3777. `cargo xtask crew`, then the program's `items`, ran here on the
  new profile.
- **The guard:** `check-siblings` lets `crates/xtask/Cargo.toml` alone
  name `shuyi-crew` and `shuyi-crew-plan`, and only as one crates.io
  release required exactly. No `git`, `path`, `registry` or `workspace`
  is allowed, in any dependency table, under a rename too
  (`crew::requirement_problems`). Every other manifest naming them
  fails, the root's included, and `shuyi-work` fails everywhere. Tests:
  `only_xtasks_manifest_depends_on_them_by_a_release`, and
  `a_requirement_that_is_no_exact_release_fails`.
- **Settled by this ticket's clauses:** 3957, 3961, 3970 and 3973 named
  `shuyi-crew.rev` or waited on 3775. They now say what holds; 3973's
  step 1 (move the pin past crew#0034 first) is met, since 0.1.0 has
  it. `docs/ROADMAP.md`'s prose line about the pin says the same.
- **Deviation:** `tools/sound-parity/footprint.ron` quotes `xtask`'s
  dependency lines in `Cargo.lock`, which now hold `shuyi-crew`. The
  quote follows, as `giving_up_covers_all_the_chain_added` asked.

- **Size:** 1,428 counted lines (`pr-size`), past the 1,000 of the
  ticket's *Split:* point, which would split off the watcher and the
  ledger's move to versions. It wouldn't split cleanly. Both read
  `shuyi-crew.rev` today, which this PR deletes, and `crew-pin --check`
  reads the pin from the manifest and the lock. So the watcher and the
  ledger move in the same PR as the pin. About 400 of the lines are
  `crew.rs`, rewritten from the install to the build.

Breaking: xtask: the Shuyi Crew pin, `shuyi-crew.rev`: gone; a project that runs the Shuyi Crew its engine pins reads the version of the `[[package]]` named `shuyi-crew` in the engine's `Cargo.lock` at its pin (which `crates/xtask/Cargo.toml` requires exactly, `=X.Y.Z`), and runs `cargo xtask crew` in the engine's checkout or `cargo install --locked shuyi-crew --version =X.Y.Z`.

```migration
since: 0.1.0
what: The engine pins Shuyi Crew by a crates.io version, not a commit in shuyi-crew.rev.
old: shuyi-crew.rev (40 hex digits and a newline)
new: Cargo.lock's `shuyi-crew` package version, required exactly by crates/xtask/Cargo.toml
before: |
  rev=$(git -C engine show "$pin:shuyi-crew.rev")
  cargo install --locked --git https://github.com/ibasho-corp/shuyi-crew --rev "$rev" shuyi-crew
after: |
  version=$(git -C engine show "$pin:Cargo.lock" | awk '/^name = "shuyi-crew"$/ { n = 1 } n && /^version = / { gsub(/"/, "", $3); print $3; exit }')
  cargo install --locked shuyi-crew --version "=$version"
find: ["shuyi-crew.rev"]
```

Game: game#1483 (the game runs the Shuyi Crew its engine pins) reads
the version from the engine's `Cargo.lock` at its pin, as the
`Breaking:` line says, in place of `shuyi-crew.rev`. Found with `gh
search code --repo ibasho-corp/visions-of-shuyi 'shuyi-crew'`: game#1483
is the only hit, an open ticket, with no code yet.

Book: none, no public item changed: `xtask` ships in no game, and the
book never names Shuyi Crew (ADR-0214 §2).

Skills: none, no schema, template, format or problem code changed: the
pin is the engine's development tooling, and the pack names Shuyi Crew
only in its pass-through openings.

Nick input: none.

Follow-ups: none
