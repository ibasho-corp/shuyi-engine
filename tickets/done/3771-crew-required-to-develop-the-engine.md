---
id: "3771"
title: "Shuyi Crew is part of developing the engine and never of what it ships: an ADR amends ADR-0210, the siblings guard holds only the shipped side, and an engine ticket may wait on a crew# ticket"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 3771 — Shuyi Crew is required to develop the engine, optional to use it

## Context

Nick decided on 2026-12-12 (`docs/decisions.md`, *Shuyi Crew is
required to develop the engine and the game, and optional to use the
engine*): "as far as developing the engine - it is required, as far as
using the engine - optional". This replaces, for the engine's own
development, the rule *the engine never waits on them* of the decision
of 2026-12-03, which ADR-0210 §2 records and three things enforce:

- `cargo xtask check-siblings` (`crates/xtask/src/siblings.rs`, in
  `gates --fast` and CI's `tickets` job) fails any mention of Shuyi Crew
  or Shuyi Studio in `.github/workflows/`, `.github/actions/`,
  `scripts/`, `crates/xtask/src/gates.rs`, `.mcp.json`,
  `.codex/config.toml` or `.claude/settings.json`'s `hooks`, a skill
  sentence that names them without "If Shuyi Crew is installed,", and a
  `Cargo.toml` naming `shuyi-work`, `shuyi-crew` or `shuyi-crew-plan`;
- the ticket lint (`crates/xtask/src/tickets/moved.rs`) fails a
  `crew#NNNN` in an engine ticket's `blocked_by`;
- `AGENTS.md`'s *Sibling repositories* says "the one rule: the engine
  never waits on them".

What the decision keeps: nothing a game gets from the engine depends on
Shuyi Crew. That side is what the guard holds from now on.

## Nick input

None: his answer above is the input.

## Scope

**In:**
- **An ADR** (`cargo xtask next-id adr`, the `write-adr` skill),
  `Amends: ADR-0210`:
  - the engine's development requires Shuyi Crew at a pinned revision
    (3772): its gates, CI, git hooks, tracked harness hooks and the
    skills that work its tickets (`.claude/skills/`) may run it;
  - what the engine ships never names or needs it: its crates but
    `xtask`, the `shuyi` command and its MCP server, `templates/`, and
    the skill pack in `skills/`. A game's developer may take Shuyi Crew
    as a pass-through, offered and never needed;
  - still no Cargo edge: the engine runs the pinned `shuyi-crew`
    program, so Shuyi Crew's dependencies never enter the engine's
    `Cargo.lock` or `cargo deny`;
  - ADR-0210's §1 (placement), §3 (the seam), §4 (separate state) and §6
    (ids) stand; §2 and §7 change as above.
- **The guard, turned to the shipped side**: `check-siblings` fails a
  mention of Shuyi Crew or Shuyi Studio in `crates/` (but
  `crates/xtask/`), `templates/` and `skills/`, unless a pack skill's
  sentence opens "If Shuyi Crew is installed," (the pass-through), and a
  `Cargo.toml` naming their packages, `crates/xtask/Cargo.toml`
  included. It no longer reads `.github/`, `scripts/`, `gates.rs`,
  `.mcp.json`, `.codex/config.toml`, `.claude/settings.json` or
  `.claude/skills/`. Its tests change to match, each old case kept as
  one that now passes or still fails.
- **The lint**: a `crew#NNNN` in `blocked_by` is allowed. It is done when
  Shuyi Crew's `main` has it in `tickets/done/`, read with `gh` as a
  `game#NNNN` is (`tickets.rs`'s game reader, generalized to a sibling
  repository), and a warning when `gh` can't read it. `tickets ready`
  waits on it as on a game ticket. A bare moved id still fails. The
  release list does too: `tickets/release.rs`'s `waits_for` keeps a
  `game#` blocker and drops every other id that isn't an open engine
  ticket, so it keeps a `crew#` one the same way (named, never
  followed), and `cargo xtask roadmap` never marks a ticket ready while
  its `crew#` blocker is open.
- **`AGENTS.md`**'s *Sibling repositories*: the new rule in place of
  "the one rule", and that a pinned Shuyi Crew is part of the setup
  (3772 writes how). `docs/ROADMAP.md`'s north-star section says so too.
- **The restored halves.** 3758 cut from the moved tickets these engine
  halves only because of the old rule. Write one engine ticket for each
  (the `write-ticket` skill), each blocked by 3772 and by its Shuyi
  Crew ticket as `crew#NNNN`:
  - crew#3703's pre-commit claim hook in `scripts/git-hooks/`;
  - crew#3708's step that gives `AGENTS.md`'s hard rule 1 its conductor
    form;
  - crew#3730's `work-ticket` §2–§3 on the journal's messages, in place
    of the messages between sessions (3729);
  - crew#3731's hooks in the tracked `.claude/settings.json`;
  - crew#3752's `reference-transaction` hook in `scripts/git-hooks/`.
- **3772's blocker**: once the lint takes `crew#` ids, add `crew#0002`
  (Shuyi Crew reads its config and runs its commands) to 3772's
  `blocked_by`.

**Out (do not do):**
- Pinning Shuyi Crew, the engine's `shuyi-crew.ron` and the CI job that
  runs it: 3772.
- Anything in Shuyi Crew's repository, or in the game's: the game runs
  the Shuyi Crew its pinned engine pins, by a game ticket.
- Changing the moved tickets in Shuyi Crew: their cuts stand there, and
  the restored halves are engine tickets.

**Estimated size:** about 1,000 lines (code 300, tests 300, docs 400).

**Split:** past 900 lines, split off the lint's `crew#` blockers (and
3772's blocker) into a new ticket.

## Implementation steps

1. The ADR.
2. `siblings.rs`: the shipped side's paths, the pack skills' opening,
   the manifests; its tests.
3. `tickets.rs` and `tickets/moved.rs`: a `crew#` blocker read from
   Shuyi Crew's `tickets/done/`; its tests; `tickets ready`.
4. `AGENTS.md`, `docs/ROADMAP.md`, `tickets/README.md`'s ids.
5. The five restored-half tickets; 3772's `blocked_by`.

## Acceptance criteria

- [x] An ADR amends ADR-0210 as *In* says, and ADR-0210's changed-by
      block names it (the index bot writes it after the merge).
- [x] `check-siblings` passes a workflow, a git hook, `gates.rs` and a
      `.claude/skills/` step that run Shuyi Crew, and fails a mention in
      `crates/cli/`, `templates/` and a `skills/` sentence without the
      opening, and a `shuyi-crew` dependency in any `Cargo.toml` (tests).
- [x] A ticket whose `blocked_by` names a `crew#` id done in Shuyi Crew
      is ready, and one naming an open one waits (tests with a fed
      `gh`); offline, a warning, as for `game#` ids.
- [x] `AGENTS.md` and `docs/ROADMAP.md` state the new rule.
- [x] The five restored-half tickets are in `tickets/open/`, each
      blocked by 3772 and its `crew#` ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-siblings` on a fixture tree per path above, passing and
  failing; the lint's `crew#` blocker, done, open and unreadable; a
  `crew#` blocker kept by `release::waits_for`, in the release's list
  and in `tickets ready`.

## Completion notes

Done as *Scope* says, with Nick's adjustment of 2026-12-12 (recorded in
`docs/decisions.md`, *the engine pins Shuyi Crew by revision until it
ships versions*): the pinned revision is a stopgap, and the pin becomes
a version in `crates/xtask/Cargo.toml` once Shuyi Crew ships versions.

- **ADR-0214** (`docs/adr/0214-crew-develops-the-engine.md`) amends
  ADR-0210 §2, §6 and §7: developing the engine requires Shuyi Crew,
  using it never does, and §3 records the pin as a revision now and a
  version later (3775). The adr-index bot writes ADR-0210's changed-by
  block from its `Amends:` line after the merge.
- **The guard** (`crates/xtask/src/siblings.rs`): `check-siblings` reads
  `crates/` but `crates/xtask/` and `templates/`, hidden files included,
  the pack's sentences in `skills/` (the opening rule as before), every
  `Cargo.toml` of the workspace, xtask's and the root's included while
  the pin is a revision, and the `crates/work` folder. It no longer reads
  `.github/`, `scripts/`, `gates.rs`, `.mcp.json`, `.codex/config.toml`,
  `.claude/settings.json` or `.claude/skills/`. Each old case is kept:
  the workflow, hook, action, script, `gates.rs`, settings and
  `.claude/skills/` cases pass in one test; the required-step cases still
  fail in the pack.
- **The lint** (`crates/xtask/src/tickets.rs`): the game's reader is now
  a sibling's (`Sibling::Game`, `Sibling::Crew`), each read only when a
  `blocked_by` names it, from `gh api` or a checkout. A `crew#NNNN`
  blocker must exist in Shuyi Crew, is done in its `tickets/done/`, and
  warns when it can't be read. `tickets ready` waits on it, and the
  release list (`release::waits_for`) keeps it, named, never followed.
- `AGENTS.md`, `docs/ROADMAP.md`, `tickets/README.md`,
  `docs/ticket-commands.md`, and the `run-gates` and `work-ticket`
  skills say the new rule and `--crew-repo`.
- Tickets 3775 (the version pin) and 3776–3780 (the restored halves of
  crew#3703, crew#3708, crew#3730, crew#3731 and crew#3752), each blocked
  by 3772 and its `crew#` ticket (3776's, crew#3703, is done already).
  3772 waits on `crew#0002` (done), and says its revision is the
  stopgap 3775 replaces.

Deviations:
- ADR-0214 amends ADR-0210 §6 too, not only §2 and §7: the rule that
  failed a `crew#` blocker was §6's.
- Nick's adjustment adds ADR-0214 §3's "version later", the decision's
  entry and ticket 3775. The guard still holds `crates/xtask/Cargo.toml`
  now, as *Scope* says; 3775 lets it alone name Shuyi Crew's packages.
- `--crew-repo <path>` on `ticket-lint` and `tickets ready`, beside
  `--game-repo`, so Shuyi Crew's tickets can be read from a checkout.
- `tickets ready` sets a ticket apart as unread only when every id it
  still waits on is a sibling's that couldn't be read; one that also
  waits on an open ticket that was read is plainly waiting. With one
  sibling this is the old rule. Its heading now says "tickets of the game
  or Shuyi Crew", and `unread.why` joins each unread sibling's reason.
- A moved id written bare in `blocked_by` now says to write `crew#NNNN`,
  not to drop the edge.

Ticket commands: no break. `ready.v1`'s descriptions name siblings'
tickets; `cargo xtask ticket-commands --check` says `ready: no break`.

No break: `xtask` ships in no game, and nothing a game gets changed.

Book: none, no public API changed.

Skills: none, no schema, template, format or problem code a game uses
changed; the pack is unchanged.

Size: 1,728 counted lines, past the split point (900) once the guard's
turn and the lint's `crew#` blockers were both finished and tested; the
restored-half tickets need the lint's `crew#` blockers, so a split would
only have stacked them.

Coordinated: no replies to the intent sent to the sessions of 2117,
3369, 2171, 3417, 2415, 2401, 2334, 3475, 2622, 2141 and 2107.

Follow-ups: 3775, 3776, 3777, 3778, 3779, 3780
