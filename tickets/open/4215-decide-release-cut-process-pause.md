---
id: "4215"
title: "Nick decides whether the first release drops its process blockers and whether process work pauses until it ships"
type: decision
milestone: After MVP
tier: 1
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 4215 — Nick decides whether the first release drops its process blockers and whether process work pauses until it ships

## Context

An outside review of the engine (2026-12-16, read from the code without
building it) said the process is outgrowing the product, and advised:
"freeze the process tickets, ship 0.1 with the grid kit it has". Five
agents checked it against the repository. On this theme the checks found:

- **The release list is mostly process.** 2005's `blocked_by`, walked
  through every blocker's blockers, names 150 tickets. 27 are open, which
  matches the roadmap's *27 tickets are left before the first release*.
  15 of the 27 add nothing a game can do:
  - **9 spare or announce a later break.** 3904 (growable types under
    ADR-0039, effort high), 3907 (no `#[deprecated]` item ships), 3934,
    3935, 3936, 3937 and 3938 (each argued exhaustive type says why it
    can't grow), 3960 (`cargo xtask api` fails a removed line no ticket
    names, effort high) and 2035 (a moved golden value needs a
    `Breaking:` line).
  - **6 are repository machinery.** 3560 (CI's path filter), 3563 (a
    tier on every open ticket), 3580 (a red `main` opens an issue), 3583
    (the no-std gate's host tests), 3905 (CI runs on `main` are never
    cancelled) and 3916 (the indexes bot's first runs).
- **12 are what a game, its author or the law needs.**
  - Six change what a game or its author gets: 2359 (animated tiles,
    tier 0, for the game), 3289 and 3292 (draw order), 3284 (modules made
    by closures, a break 3518 found), 3591 (`shuyi setup --yes` on
    Linux) and 3761 (an MCP tool's file stays in the project).
  - Two are docs an adopter reads: 2786 (the cookbook, effort high) and
    2843 (the README and how-to pages).
  - Two are release duties to users: 3511 (the published minimum Rust;
    the review saw the exact Rust 1.100 pin trip the smoke test) and
    3512 (a security runbook).
  - Two are legal: 3529 (the legal stance, including agent-written
    code) and 2847 (the provenance policy, which waits for it).
- **Nick's own rule already points at the 9.** D-2026-12-01.1: "Nothing
  joins the first release only to spare a later break." D-2026-12-01.6:
  1.0 is for turn-based and grid games, and says so. That is the
  review's "grid kit". 3913 (Context) found that agents, not Nick, added
  most of the list's growth since 2026-11-28. On 2026-12-14 Nick let a
  follow-up of a listed ticket join on its own (D-2026-12-14.3) and kept
  3916 and 3934 to 3938 as such follow-ups (D-2026-12-14.4). This ticket
  asks him again with the whole list in front of him.
- **The rest of the work leans less to process than the release list
  does.**
  - In the 30 days to 2026-12-16, 123 of 427 ticket PRs (29%) were
    repository tickets (blocks 20xx, 35xx, 39xx).
  - In the same 30 days, about 87k lines were added to `crates/xtask`
    and `crates/guard`, against 147k to the engine's runtime crates and
    74k to `shuyi-cli`.
  - 107 of the 851 open tickets are in the repository blocks.
  - About 27 of the last sweep's 108 tickets (#1005) are about the
    repository's own tooling. Many of the others delete engine lines.
- **The line counts, corrected.** The review's "240k lines of tooling
  against 30k of core" counts `shuyi-cli`, which ships: it is the `shuyi`
  CLI and MCP server a game's author installs. Code for this repository
  alone is `xtask` plus `shuyi-guard`, about 106k of 603k lines. The
  engine's runtime crates are about 314k, of which `shuyi-core` is 30k.

What each process blocker does stays possible after the release. Nick
picks the tickets (D-2026-11-28.49), so a dropped one can still be
worked; it just stops holding the release.

## Nick input

**Decision:** the four questions below, asked once with the `ask-nick`
skill, each with the facts above in a few lines and the 27 tickets as a
table: id, one-line *what*, effort, and keep or drop.

## Open questions

- Q1 [product] Does the first release (2005) drop the 15 process
  blockers (3904, 3907, 3934, 3935, 3936, 3937, 3938, 3960, 2035, 3560,
  3563, 3580, 3583, 3905, 3916) and keep the 12 others (2359, 3284, 3289,
  3292, 3591, 3761, 2786, 2843, 3511, 3512, 3529, 2847)? Each dropped
  ticket stays open as `After MVP`, tier 2, and may still be worked. |
  default: yes, drop all 15; the release proves its CI verdict by a
  re-run on the commit to tag (D-2026-11-28.48) without 3905, and
  D-2026-12-01.1 says breaks come in later versions | open
- Q2 [product] Do follow-ups stop joining the release on their own,
  so that only Nick's word adds a ticket to 2005 from now on
  (D-2026-12-14.3 revised)? | default: yes; 3913 then shrinks to one
  lint error and no new frontmatter field | open
- Q3 [product] Until 2005 is tagged, do sessions start no repository
  ticket (blocks 20xx, 35xx, 39xx, 42xx) unless Nick names it or a gate
  is broken (it fails a correct change or passes a wrong one)? Retros,
  audits and sweeps may still file them, as `After MVP` (D-2026-11-28.51
  stands). | default: yes, a pause on starting process work, not on
  filing it | open
- Q4 [product] Do 2887 (the README says which kinds of game work
  today, and stops calling built work parked) and 2888 (the book's
  contents and `llms.txt` mark each planned guide) join the first
  release? The outside review read both pages as they stand. |
  default: yes, both: each is one docs-and-site PR, and the release
  should claim neither more range than it has nor less | open

## Scope

**In:**
- One `ask-nick` session with Q1 to Q4, shared with 4216 (a person
  reads the core) when it is open. Recount the 27 open blockers
  first (the walk in *Implementation steps*, step 1), and ask about the
  recount.
- Nick's answers as one dated section of `docs/decisions.md`, with his
  words verbatim, rule ids, and one `2005 waits for` sentence that lists
  every id he keeps. Mark the rules it changes, D-2026-12-14.3 and
  D-2026-12-14.4, with `Revised by:` or `Narrowed by:`.
- 2005's `blocked_by` and its Context made to match: a dropped id
  leaves the list, and a paragraph names the decision and what left.
- Each dropped ticket: `milestone: After MVP` and `tier: 2`. Its Context
  gains one sentence naming the decision. Its title drops "Before the
  first release" where it has it (3904, 3934 to 3938).
- 3913 edited to follow Q2, as that ticket's own Context says.
- Q4: if yes, 2887 and 2888 get `milestone: MVP` and `tier: 1`,
  join 2005's `blocked_by` and the `2005 waits for` sentence; if no,
  they stay After MVP.

**Out (do not do):**
- Closing or deleting any dropped ticket. They stay open.
- Working any of the 27.
- Capping the backlog, ranking tracks, or changing what Nick picks
  (D-2026-11-28.49).
- Editing the roadmap's *Left before the release* list or
  `docs/standing-rules.md` by hand. The adr-index bot writes both on
  `main` (3906).
- Any new lint, field or check. If Nick answers yes to Q3, the pause is
  his rule in `docs/decisions.md` and needs no machinery.

## Implementation steps

1. Recount 2005's open blockers. Walk `blocked_by` from 2005 through
   `tickets/open` and `tickets/done` and list the open ones with type,
   effort and title. Sort each into a group named in the Context. A
   ticket filed since 2026-12-16 is placed by the same test: does a game,
   its author or a user of the published crates see it?
2. Ask Q1 to Q4 with `ask-nick`, as one batched question, with the
   table and the facts.
3. Write the dated section in `docs/decisions.md`: his words, the rules
   with their `D-` ids and topics (`releases`, `process`), and the
   `2005 waits for` sentence. Add `Revised by:` or `Narrowed by:` to the
   rules it changes.
4. Edit `tickets/open/2005-*.md`: its `blocked_by` (keep the done ids;
   drop only the open ids Nick dropped), and a Context paragraph.
5. Edit each dropped ticket's frontmatter and Context (Scope, *In*).
6. Edit 3913 for Q2.
7. Run `cargo xtask ticket-lint`. 2099's check fails an open `MVP`
   ticket that 2005 doesn't name, so each dropped ticket must be
   `After MVP`. Then run `cargo xtask gates --fast`.

## Acceptance criteria

- [ ] `docs/decisions.md` has one dated section with Nick's words, rule
      ids, and a `2005 waits for` sentence listing every open blocker he
      kept.
- [ ] D-2026-12-14.3 and D-2026-12-14.4 carry `Revised by:` or
      `Narrowed by:` as his answers require.
- [ ] Each open id in 2005's `blocked_by` is named by that sentence, and
      no open id Nick dropped is left in it.
- [ ] Each dropped ticket is in `tickets/open/` with `milestone: After
      MVP`, `tier: 2`, and a Context sentence naming the decision.
- [ ] 3913's scope and `## Nick input` follow Q2.
- [ ] Every line of `## Open questions` here is `settled by nick:` with
      the section's heading.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema,
      template, format or problem code, or the completion notes have a
      `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` passes locally.

## Tests required

- Unit: none. No code changes.
- Integration: `cargo xtask ticket-lint` passes on the edited tickets.
  This is 2099's check that every open `MVP` ticket is in 2005's list.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to 4215)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
