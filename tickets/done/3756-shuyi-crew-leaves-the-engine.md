---
id: "3756"
title: "The orchestrator leaves the engine as Shuyi Crew: an ADR places it in a repository of its own, AGENTS.md says the engine never waits on it, and the ticket lint knows `crew#` ids, moved tickets and a guard that no engine gate runs it"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3756 — The orchestrator leaves the engine as Shuyi Crew, and the engine never waits on it

## Context

Nick decided on 2026-12-03 (`docs/decisions.md`, *the orchestrator and
the studio's mod leave the engine, as Shuyi Crew and Shuyi Studio*) that
the studio's orchestrator and its harness mod are their own projects,
usable outside a game engine: **Shuyi Crew** (the planner, live state,
landing, status, context packs, the conductor and its loop, messages
between runs) and **Shuyi Studio** (the plugins and hooks that reshape a
harness), both in one new repository, `ibasho-corp/shuyi-crew`, for now.
He asked that the split be "very low friction with our engine process".

ADR-0187 (`docs/adr/0187-the-studio-state-as-data-a-pure-planner-thin-adapters.md`)
placed all of it inside the engine: a crate `crates/work` (`shuyi-work`),
a `shuyi work` subcommand of `shuyi-cli`, a `tools/layers.ron` line,
`shuyi://status` in the engine's MCP and the journal's schema in
`crates/cli/schemas/`. None of that is built yet (no `crates/work`, no
`shuyi-work` line in `tools/layers.ron`, checked 2026-12-03), so the
split costs no code move, only the record, a lint change and a guard.

This ticket is the engine's half that must land before the tickets move
(3758). 3757 creates the repository, in parallel.

The design behind the three tickets was worked out on 2026-12-03 by five
read-only agents (three surveys, a design and an adversarial review),
summarized here and in 3757 and 3758.

## Nick input

None. The decision is recorded.

## Scope

**In:**
- An ADR (the `write-adr` skill) that amends ADR-0187, with an
  "Amended by" line added to ADR-0187:
  - **Placement:** Shuyi Crew and Shuyi Studio live in
    `ibasho-corp/shuyi-crew`. The engine gets no `crates/work`, no
    `shuyi-work` or `shuyi-crew` package, no `shuyi work` subcommand, no
    `tools/layers.ron` line for it, and nothing of its journal or status
    in the engine's MCP contract (so no contract VERSION bump, ADR-0150,
    ever follows one of its changes).
  - **The one rule:** dependencies point from Shuyi Crew to the engine's
    commands, never back. No engine gate, CI job, git hook, tracked
    harness hook (`.claude/settings.json` `hooks`, `.codex/config.toml`)
    or required skill step runs Shuyi Crew or Shuyi Studio; the engine
    has no Cargo edge to them (`deny.toml` keeps `allow-git = []`); no
    engine ticket has a `crew#` id in `blocked_by`.
  - **The seam:** Shuyi Crew reaches a project through the commands it
    names in a config file at the project's root (3757 names the file
    and its schema). For the engine those are today's `cargo xtask
    tickets footprint|conflicts|doubt` and `cargo xtask next-id`. The
    engine owns those commands and their JSON; Shuyi Crew adapts, and
    asks for a new command or field with a ticket here, the way the game
    asks.
  - **Separate state:** Shuyi Crew keeps its refs under
    `refs/shuyi-crew/*` and its files under
    `<git common dir>/shuyi-crew/`. The engine keeps `refs/shuyi/*`
    (`next-id`, 3564; claims, 3572) and `<git common dir>/shuyi/`.
  - **What stays the engine's and keeps changing here:** `next-id`, the
    ticket lint, `tickets footprint`, `conflicts` and `doubt`,
    `check-merges` and `mend-merges`, the ADR index bot, `shuyi-guard`
    (3741), and the `work-ticket` skill's messages between sessions
    (3729), which stay the protocol when Shuyi Crew isn't installed.
- `AGENTS.md`: a short part *Sibling repositories* under *Working with
  the game repository*: what Shuyi Crew and Shuyi Studio are, the one
  rule, the `crew#NNNN` prefix, that rule 12 is about other people's
  projects and not ours, and that a request from Shuyi Crew becomes a
  ticket here as a request from the game does.
- `docs/ROADMAP.md`: the north star's part (*The north star: a studio
  for games in one pane*) says the studio is built in Shuyi Crew and
  names what stays engine work. It no longer plans `crates/work` or
  `shuyi work` as engine work.
- The ticket lint (`crates/xtask/src/tickets.rs` and its modules):
  - a new data file `tools/moved-tickets.ron`: each moved ticket id and
    the sibling it went to (`"3701": "crew"`), empty in this ticket
    (3758 fills it), with a row in the docs map (`docs/README.md`);
  - a `crew#NNNN` in an engine ticket's `blocked_by` fails: "the engine
    never waits on Shuyi Crew: drop the edge, or file what the engine
    needs as its own ticket here";
  - an id listed in `tools/moved-tickets.ron`, written bare (not as
    `crew#NNNN`) anywhere in an **open** engine ticket's text or
    `blocked_by`, fails, saying the fix ("write `crew#3701`: 3701 moved
    to Shuyi Crew"). Done tickets, ADRs, research and
    `docs/decisions.md` are history and are not read;
  - `names_a_ticket` (`tickets.rs`, beside `GAME_PREFIX`) accepts
    `crew#NNNN`, so an unticked criterion can say "(not done: moved to
    crew#3701)" (`tickets/criteria.rs`, `check_not_done_targets`);
  - `crates/xtask/src/links.rs`'s `PLAIN` list gains `"crew#"`.
- **The guard (rule 14) for the one rule:** a check that runs in `cargo
  xtask gates --fast` (so the pre-push hook and CI both run it) and
  fails when any of these appears:
  - the word `shuyi-crew` or `shuyi-studio` in `.github/workflows/`,
    `scripts/git-hooks/`, `crates/xtask/src/gates.rs`, `.mcp.json`,
    `.codex/config.toml`, or the `hooks` object of
    `.claude/settings.json` (an `enabledPlugins` or
    `extraKnownMarketplaces` entry is allowed: enabling a plugin is
    each user's choice, and the mod fails open, 3757);
  - in the skills (`.claude/skills/`, `skills/`), a sentence naming
    them, as a command (`shuyi-crew`, `shuyi-studio`) or by name
    ("Shuyi Crew", "Shuyi Studio", any case), that doesn't open with
    the condition for each one it names: "If Shuyi Crew is installed,",
    "If Shuyi Studio is installed,", or "If Shuyi Crew and Shuyi Studio
    are installed," for a sentence naming both (a list item or
    paragraph of its own); or that opens so but goes on
    to "otherwise", "else", "if not" or "install": so no required skill
    step runs them. The optional form is one fixed opening with nothing
    after it for the case where they are absent;
  - a `crates/work` folder, or a package or dependency named
    `shuyi-work` (ADR-0187's name), `shuyi-crew` or `shuyi-crew-plan`
    in any `Cargo.toml` of the workspace.
  It also stops anyone from starting ADR-0187's in-engine plan by
  mistake before 3758 moves the tickets out.
- `tickets/README.md`: the `crew#NNNN` prefix beside `game#NNNN` (its
  *Ticket ids* paragraph and the `blocked_by` example), and that a
  `crew#` id is never a blocker. The `write-ticket` skill's *Check the
  dependency chain* says the same in one line.

**Out (do not do):**
- Moving, deleting or rewriting the studio's tickets: 3758.
- Creating the repository or anything in it: 3757.
- Looking up `crew#` ids on GitHub, as the lint does for `game#`: no
  engine ticket may wait on one, so there is nothing to check.
- Changing `next-id`: it never fills a gap (`crates/xtask/src/ids.rs`),
  and the highest 37xx id stays in the engine, so a moved number is
  never handed out again.
- Changing `release.rs` or `--game-repo`: a `crew#` id can't be a
  blocker, so the first release never waits on one.
- A Cargo edge, a pin, a Dependabot entry, a CI job or a
  `DEPENDENT_WORKFLOWS` row for Shuyi Crew: the engine doesn't depend on
  it. Shuyi Crew's own CI checks itself against the engine's `main`
  (3757).
- The `agents:` frontmatter key (3733's engine half, which 3758
  rewrites 3733 to hold).

**Estimated size:** about 1,100 lines (code 350, tests 400, docs 350).

**Split:** past 900 lines, split off the guard check (its bullet in
*In*, steps 6–7) into a new ticket, and leave its acceptance box here
unticked with "(not done: moved to NNNN)".

## Implementation steps

1. Write the ADR with the `write-adr` skill (`cargo xtask next-id adr`),
   from the *In* list above; add "Amended by ADR-NNNN" to ADR-0187's
   header. Keep ADR-0187's body: it stays the design Shuyi Crew builds,
   apart from where it lives.
2. Edit `AGENTS.md` and `docs/ROADMAP.md` as *In* says.
3. Add `tools/moved-tickets.ron` (a map, empty: `{}`), a reader in the
   ticket lint, and its docs-map row.
4. In `crates/xtask/src/tickets.rs`: a `CREW_PREFIX` beside
   `GAME_PREFIX`; refuse it in `check_blocked_by_exists`; accept it in
   `names_a_ticket`. Add the bare-moved-id check over open tickets'
   text and `blocked_by`, matching a four-digit id at word boundaries
   and skipping one written right after a `#` (`crew#3701`,
   `game#3701`, `engine#3701`, a PR's `#3701`): only a bare id is
   checked.
5. Add `"crew#"` to `PLAIN` in `crates/xtask/src/links.rs`.
6. Write the guard as a small check, for example `cargo xtask
   check-siblings` (`crates/xtask/src/siblings.rs`), and call it from
   `gates --fast` in `crates/xtask/src/gates.rs`. Its file list and
   words are constants in one place, each with the reason.
7. If the check adds a CI job instead of riding an existing one, give it
   its row in `tools/ci-jobs.ron` (ADR-0188).
8. `tickets/README.md` and the `write-ticket` skill, as *In* says; run
   `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [x] The ADR exists, says it amends ADR-0187, and states the
      placement, the one rule, the seam and the separate state; ADR-0187
      has its "Amended by" line.
- [x] `AGENTS.md` has the *Sibling repositories* part with the one rule
      and the `crew#NNNN` prefix.
- [x] `docs/ROADMAP.md` no longer plans `crates/work` or a `shuyi work`
      subcommand as engine work, and names Shuyi Crew.
- [x] The lint fails `blocked_by: ["crew#3701"]` on an engine ticket,
      with the message in *In* (unit test).
- [x] With `"3701": "crew"` in a test's moved list, the lint fails an
      open ticket whose text says "after 3701" or whose `blocked_by`
      holds `"3701"`, and its message names `crew#3701`; it passes the
      same ticket written with `crew#3701`, an open ticket that says
      `game#3701` or `#3701`, and a done ticket that says "3701" (unit
      tests).
- [x] `(not done: moved to crew#3701)` passes `check_not_done_targets`
      (unit test).
- [x] The guard passes on this branch, and fails on each planted case
      in its tests: `shuyi-crew` in a workflow file, in a git hook, in
      `.claude/settings.json`'s `hooks`, a skill step "run
      `shuyi-crew status`", a skill step "run `shuyi-crew status` (it
      helps if installed)", a step "Run Shuyi Crew before starting a
      ticket", the item "If Shuyi Crew is installed, report its
      version; otherwise install and run `shuyi-crew status`.", the
      item "If Shuyi Crew is installed, run `shuyi-studio`.", and a
      `crates/work/Cargo.toml`; an
      `enabledPlugins` entry for `shuyi-studio` and a skill item "If
      Shuyi Crew is installed, run `shuyi-crew status`." pass.
- [x] `cargo xtask gates --fast` runs the guard.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint's three rules (the `crew#` blocker, the bare moved id,
  the not-done target), each passing and failing case above.
- Unit: the guard over a temporary tree with each planted case, and the
  allowed `enabledPlugins` entry.
- Integration: `cargo xtask gates --fast` on this branch passes.

## Completion notes

- **Done:** ADR-0210 (amends ADR-0187: placement, the one rule, the
  seam, separate state, what stays the engine's, `crew#` ids, the
  guard). `AGENTS.md` has *Sibling repositories*; `docs/ROADMAP.md`'s
  north star says the studio is built in Shuyi Crew and plans no
  `crates/work` or `shuyi work`; `tickets/README.md` and the
  `write-ticket` skill say a `crew#` id is never a blocker; the docs
  map has a row for `tools/moved-tickets.ron` (empty, `{}`).
- **The lint** (`crates/xtask/src/tickets/moved.rs`): a `crew#` id in
  `blocked_by` fails; a moved id written bare in an open ticket's title,
  text or `blocked_by` fails and names `crew#NNNN` (an id right after a
  `#` is not bare, through `named_ids`); `names_a_ticket` accepts
  `crew#NNNN`; `links.rs`'s `PLAIN` has `crew#`.
- **The guard:** `cargo xtask check-siblings`
  (`crates/xtask/src/siblings.rs`), a `--fast` gate and a step of CI's
  `tickets` job, with its files, words and openings as constants, each
  with its reason. It passes on this branch.
- **Deviations:**
  - ADR-0187's "Amended by" line is not written by hand: since ADR-0205
    the adr-index bot writes the changed-by block on `main` from
    ADR-0210's `Amends:` line, and `check-docs` fails a PR that edits an
    older ADR. The criterion holds once the bot runs after the merge.
  - CI's jobs run their steps one by one, so the guard is also a step of
    the `tickets` job in `.github/workflows/ci.yml` (no new job, so no
    `tools/ci-jobs.ron` row).
  - `tools/sound-parity/footprint.ron` quotes the fast-gates test that
    lists the gates; its quote now has `siblings` (the give-up test
    held it).
  - From the review: the guard reads all of `scripts/` and
    `.github/actions/` (what the workflows run), not only
    `scripts/git-hooks/`, and holds each sentence of a skill step that
    names them to its own opening, not only the step's first; its
    Markdown reading matches code spans and fences to their openings,
    skips abbreviations, reads hidden actions and linked folders (each
    once), and leaves out another checkout inside the tree; a `crew#` id
    is a word of its own; a moved id in `blocked_by` says to drop the
    edge; and `tools/moved-tickets.ron` takes `"retired"` for an id
    deleted as replaced (3702), whose message says to drop it (3758's
    text now lists 3702 so).
  - The guard also reads `.mcp.json`, which the ticket lists, and a
    missing `tools/moved-tickets.ron` reads as empty (a fixture's tree);
    a test holds the repository's own to exist.
  - The size passed the ticket's 900-line split point (`pr-size`: 1,405
    counted lines, with the review's fixes) with the guard already finished and tested, so
    it lands here (`work-ticket` §3, *A split keeps finished work*).
- **Handoff:** 3758 has a **From 3756 (done)** note: it fills
  `tools/moved-tickets.ron`, and a `work-ticket` step it carves that
  names Shuyi Crew opens "If Shuyi Crew is installed,". 3758 and 3768
  now name ADR-0210 instead of "the ADR of 3756".
- No break, no behaviour change a game sees: only `xtask`, the docs and
  the tickets change.

Book: none, no public API, format or schema changed; this is the repository's process.
Skills: none, no schema, template, format or problem code changed; the skill pack's games never meet `crew#` ids.
Game: nothing to adopt, `game#3701` is only a lint test's example, and the game sees no change.
Follow-ups: none
