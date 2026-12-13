---
id: "3771"
title: "Shuyi Crew is part of developing the engine and never of what it ships: an ADR amends ADR-0210, the siblings guard holds only the shipped side, and an engine ticket may wait on a crew# ticket"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] An ADR amends ADR-0210 as *In* says, and ADR-0210's changed-by
      block names it (the index bot writes it after the merge).
- [ ] `check-siblings` passes a workflow, a git hook, `gates.rs` and a
      `.claude/skills/` step that run Shuyi Crew, and fails a mention in
      `crates/cli/`, `templates/` and a `skills/` sentence without the
      opening, and a `shuyi-crew` dependency in any `Cargo.toml` (tests).
- [ ] A ticket whose `blocked_by` names a `crew#` id done in Shuyi Crew
      is ready, and one naming an open one waits (tests with a fed
      `gh`); offline, a warning, as for `game#` ids.
- [ ] `AGENTS.md` and `docs/ROADMAP.md` state the new rule.
- [ ] The five restored-half tickets are in `tickets/open/`, each
      blocked by 3772 and its `crew#` ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `check-siblings` on a fixture tree per path above, passing and
  failing; the lint's `crew#` blocker, done, open and unreadable; a
  `crew#` blocker kept by `release::waits_for`, in the release's list
  and in `tickets ready`.

## Progress

- Steps 2–3: `check-siblings` holds the shipped side (crates but xtask,
  templates, the pack, every manifest); the lint, `tickets ready` and the
  release list take `crew#` blockers (`--crew-repo`). Tests pass. Next: the
  ADR (0214), with Nick's adjustment: the revision pin is a stopgap, a
  version in `crates/xtask/Cargo.toml` once Shuyi Crew ships versions
  (3775).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
