# AGENTS.md

How to work on Shuyi Engine, for people and coding agents alike
(Claude Code reads it through `CLAUDE.md`, Codex directly).

Shuyi Engine is an open-source 2D game engine in Rust (MIT OR Apache-2.0).
It is carved out of the game **Visions of Shuyi**
(`github.com/ibasho-corp/visions-of-shuyi`), a paid, proprietary game. That
game stays the engine's first user. What the engine is: [`README.md`](README.md).
The plan, in product terms: [`docs/ROADMAP.md`](docs/ROADMAP.md), for a
product question (`cargo xtask tickets ready` reads its order).

The docs map, [`docs/README.md`](docs/README.md), says where each kind of
fact is written: look up the rows for what you change. The repository's
parts: [`docs/repository.md`](docs/repository.md).

## Shared instructions and skills

The workflows live in `.claude/skills/`, which Codex finds through
`.agents/skills/` (the `document` skill), and a ticket's `model` line is
read as `tickets/README.md`'s *Model and effort guidance* says. Use the
current harness's tools, run a workflow's required checks yourself where
no hook runs them, and never change another harness's settings to make a
shared instruction work.

## Who decides what

- **Nick (owner)** decides the product: the name, the license, when
  things go public, who may contribute, which parked work starts, and
  anything that changes what the game gets. He does **not** review code
  and doesn't want technical questions. Ask him product questions with
  the `ask-nick` skill. His answers are in
  [`docs/decisions.md`](docs/decisions.md).
- **The coding agent** decides everything technical and records significant
  choices as ADRs in `docs/adr/` (the `write-adr` skill).

## Hard rules

1. **One ticket per worker** from `tickets/open/`, with the
   `work-ticket` skill. Each worker works one ticket: one ticket = one
   branch = one PR, and the PR moves the ticket to `tickets/done/`. A
   chat may conduct several workers at once through Shuyi Crew's
   conductor, up to the user's agent count, a hard cap on the whole
   task (`work-ticket` §1, [decision of 2026-11-28](docs/decisions.md#2026-11-28-the-north-star-a-studio-for-games-in-one-pane),
   `D-2026-11-28.40`). Two exceptions, each one PR:
   - a GitHub issue labelled `sonar`, filed weekly from SonarCloud and
     fixed with the `sonar-fix` skill
     ([ADR-0017](docs/adr/0017-sonar-backlog-becomes-batched-github-issues.md));
   - a Dependabot PR, or a GitHub issue labelled `advisory` from the
     weekly advisory check, worked with the `dependency-upkeep` skill
     ([ADR-0037](docs/adr/0037-dependency-upkeep-dependabot-a-weekly-advisory-check-workflow-audits-and-bot-work-as-its-own-ticket.md)).
   A post for the website's News is Nick's content, not engine work: a
   `Post: …` PR with no ticket (the `write-post` skill, ticket 2805).
2. **No unticketed work.** Found something else to do? Write a ticket
   (`write-ticket` skill).
3. **Parked tickets stay parked.** A ticket whose title starts with
   `Parked:` is not started until Nick unparks it ([`docs/ROADMAP.md`](docs/ROADMAP.md)).
4. **Nothing of the game in the engine.** No game crate, no file from the
   game's `assets/`, no class, character, story, map or bought art, and no
   game-specific rule. The game uses the engine like any other game would.
   When unsure whether something is engine or game, it is game.
5. **Respect the layers** ([ADR-0002](docs/adr/0002-inherited-rules-layers-determinism-skins-actions-tests-licenses.md)):
   - the core is pure and deterministic (no I/O, no clock, no floats in a
     simulation);
   - state changes only through commands (turn games) or inputs per step
     (tick games);
   - a screen asks where it runs through `ctx.platform`, never a
     `cfg!`, and the rules never read it ([ADR-0060](docs/adr/0060-platform-facts-at-run-time-read-from-the-targets-profile-handed-through-setup-and-read-by-screens-never-by-rules.md));
   - only platform backends touch windows, files, audio devices and
     the clock: `shuyi-app` (macroquad), and later `shuyi-playdate`,
     `shuyi-gba`, `shuyi-nds` and private console backends ([ADR-0008](docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)).
   - [`tools/layers.ron`](tools/layers.ron) holds the layers as data, and
     `cargo xtask check-layers` checks them ([ADR-0032](docs/adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md)).
     A new engine crate, engine edge or outside crate of a pure crate adds
     its line there in the same PR.
6. **Tests are the review.** Nick reviews no code, so the gates are the
   review: run the `run-gates` skill before pushing (fast gates locally,
   the full gates in CI,
   [ADR-0166](docs/adr/0166-fast-gates-locally-the-full-gates-in-ci.md)).
   Never weaken a gate to pass it. A scanner's finding wrong here is
   argued with in its file, with why, never with `// NOSONAR` or
   `#[allow]` (`run-gates`, *Hooks and scanners*; `sonar-triage`). CodeRabbit's
   comments are advice
   ([ADR-0174](docs/adr/0174-coderabbit-reviews-every-pr-as-advice.md)),
   and it reviews only a PR that adds an ADR and changes code, once, on request
   ([ADR-0233](docs/adr/0233-coderabbit-reviews-on-request-for-big-changes.md)).
7. **Licenses.** Ship only dependencies and assets under ADR-0002 §8's
   permissive licenses: no copyleft (GPL, LGPL, MPL), nothing
   non-commercial or paid. Check default features for denied code
   (ADR-0004 §7). Other assets go in `THIRD_PARTY_ASSETS.md`. No copyleft
   source in a session here
   ([ADR-0250](docs/adr/0250-agent-written-code-provenance.md)).
8. **Never hard-code a key.** Engine code and games react to actions, and
   text names keys through the player's keymap (`input-actions` skill).
9. **Graphics are a skin.** Logic builds plain-data views and scenes, and a
   skin paints them. Tests of what happened read the scene or the state;
   only tests of a look read cells, colors and sprite items.
10. **Formats are plugins** ([ADR-0007](docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)).
    An asset kind is never tied to one file format. Standard formats always
    load. Our text formats stay the source of truth, and an optimized format
    is derived from them and tested equal.
11. **Never write a bare `@word` on GitHub** (PR title or body, commit
    message, comment, release notes). GitHub turns it into a mention of
    that user. Put it in backticks or drop the `@`.
12. **Never open a PR or an issue on another project** ([decision of 2026-11-10](docs/decisions.md#2026-11-10-no-prs-or-issues-on-other-projects)).
    A bug in a dependency is fixed or worked around here, in this
    repository, and stays so until a release of the dependency fixes it
    on its own. No ticket plans a PR or an issue upstream, or waits on
    one.
13. **An optional dependency that makes games bigger is a toggle**
    ([decision of 2026-11-24](docs/decisions.md#2026-11-24-an-optional-dependency-that-makes-games-bigger-is-a-toggle)).
    A new dependency a game doesn't strictly need, and that adds to a
    shipped game's size, comes behind a cargo feature a game can turn
    off. The ticket says its default and how much bigger a game gets.
14. **A fixed problem stays fixed** (ticket 3574). A fix covers the
    problem's whole class (every writer, thread, test or path of its
    kind), not the one instance that failed, and leaves a guard that
    fails when it comes back: a test, a `cargo xtask` check, a lint.
    A sentence in a skill or the notes is not a guard. The ticket's
    `Guard:` line names it (the `work-ticket` skill, §5).

## When the task or the setup is broken

A missing tool, a failed credential, a command that fails silently, a
ticket that contradicts the code: stop that step, tell the user the exact
command and error, and record it in the ticket's completion notes or a new
ticket (`write-ticket`). A broken setup is never a reason to route around
a gate or a hook.

## Working with the game repository

- The game depends on this repository by a pinned git revision (its
  `shuyi-engine.rev`). A game change that needs an engine change is an
  engine PR here first, then a game PR that moves the pin.
- A change here must not break the game at its next pin bump: when an
  API changes, write a `Breaking:` line in the ticket's completion notes
  (CI's `api` job finds the change, [ADR-0038](docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md)),
  and the game's PR that moves the pin follows it.
- Ticket ids: `1119`–`1150` came from the game with their numbers;
  engine tickets are `2001` and up; any other bare four-digit id is a
  game ticket, a prefixed one (`game#`, `crew#`) its prefix's
  repository's. "ADR-NNNN" is ours; "game ADR-NNNN" the game's.
- A request from the game: the `write-ticket` skill. Origins:
  [`docs/carve.md`](docs/carve.md).

### Sibling repositories

**Shuyi Crew** (the orchestrator) and **Shuyi Studio** are Nick's, free,
in `github.com/ibasho-corp/shuyi-crew`. **Shuyi Crew is required to develop the engine, and optional
to use it** ([decision of 2026-12-12](docs/decisions.md#2026-12-12-shuyi-crew-is-required-to-develop-the-engine-and-the-game-and-optional-to-use-the-engine),
[ADR-0214](docs/adr/0214-crew-develops-the-engine.md)): the engine's
gates, CI, hooks and workflows may run it, pinned
([`docs/crew-pins.md`](docs/crew-pins.md)), but nothing the engine ships
needs it (ADR-0248); `cargo xtask check-siblings` holds the shipped side.
Rule 12 is about other people's projects: a ticket may wait on one of
Shuyi Crew's.

## Environment

- Nick's machine: Windows 11, the **GNU** Rust host toolchain, MSYS2's
  mingw-w64 on `PATH`, and **no MSVC** (not installed): never require it
  locally; CI may use it. Setup: `run-gates`' `reference/setup.md`.
- Set git's hooks once per clone: `git config core.hooksPath
  scripts/git-hooks`. The pre-push hook runs the fast gates; a
  work-in-progress push is `SHUYI_WIP_PUSH=1 git push`, never
  `--no-verify` (`run-gates`' `reference/hooks.md`).
- The command guard, `shuyi-guard`, reads each shell command an agent
  runs before it runs; its refusal names the allowed form. Where no hook
  runs it (no pre-tool hook, or hooks off), keep its rules by hand: no
  forced push, no bare `git stash pop`, `drop` or `clear`, no rename of
  an open PR's branch, no `--no-verify`, no change to `core.hooksPath`,
  no `git worktree remove` or `move` of a relative path, and no `git
  reset --hard` or `git clean -f` outside a scratch folder.
- Never run mutation testing or `cargo xtask eval-run` on Nick's machine
  (CI runs them).
- The pinned Rust (`rust-toolchain.toml`) moves with the `bump-rust` skill.
