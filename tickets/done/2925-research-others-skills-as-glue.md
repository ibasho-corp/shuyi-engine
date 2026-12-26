---
id: "2925"
title: "Research: what Matt Pocock's and Lauren Tan's published agent skills do that the studio's loop should do on its own, behind the scenes, in our own words"
type: research
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: sign-off
completed: 2026-12-03
---

# 2925 — Research: others' skills, as the loop's glue

## Context

Nick, 2026-12-02 (`docs/decisions.md`, *the studio's layers serve the
engine too, and sessions talk while they work*, its rules on the loop):
"we should take a bit of inspiration from i..e Lauren Tan and Matt
Pocock skills for making some bits work but without outright stealing
all their ideas bc a lot of this should be automatic behind the scenes
glue … I want a nice looping infra".

What a search found on 2026-12-02 (to check again on the day):

- **Matt Pocock's skills** (`github.com/mattpocock/skills`, also a
  Claude Code plugin): about 36 engineering skills, among them turning
  a talk into a PRD and the PRD into issues, triage, "grill" sessions
  against the docs, TDD, diagnosing bugs, domain modelling, codebase
  design and architecture review, and a hook set that blocks dangerous
  git commands. Each is a skill the user calls.
- **Lauren Tan** (`poteto`): her `pstack`, first for Cursor, and a
  `poteto-mode` (concise answers, deliberate sub-agents, verified work)
  appear in ports by others; which repository is hers, and its license,
  is not settled by the search.

The studio's design (ADR-0187) already holds the loop's state as data
and its rules in the CLI; what it lacks is the habits that make each
worker good at its one ticket and the conductor good at the graph. The
point here is the reverse of those collections: what a user calls by
name there, the studio should do without being asked.

## Nick input

**Sign-off:** Nick reads the report's table (each idea, where it would
live in the studio, and whether it runs on its own) and says which ideas
he wants built, before their tickets are written.

## Scope

**In:**
- **Read each collection at its source**, with the commit read: each
  skill's purpose, its trigger, its steps, and its license. Name which
  of Lauren Tan's are hers and which are others' ports.
- **A table, one row per idea:** what it does; which of the studio's
  layers it fits (planning from a brief or a goal, 3719 and 3732; a
  worker's ticket, the `work-ticket` skill; the questions, 3712; the
  validator, 3714; the messages between sessions, 3730; the floor's
  hooks, ADR-0187 §6); whether it can run automatically (a hook, a
  CLI step, a skill section the loop always takes) or must stay a
  command the user calls; and what it costs per ticket.
- **What the studio already does better or differently**, with the
  ticket that does it, so nothing is built twice.
- **The rules on borrowing:** an idea is written in our own words; no
  skill's text, example or name is copied; an idea from a collection
  whose license isn't permissive under ADR-0002 §8 is named as seen and
  not used.
- **Output:** `docs/research/2925-skills-as-glue.md`, and after Nick's
  sign-off, the build tickets (`write-ticket`), each one PR, each
  naming the studio ticket it extends.

**Out (do not do):**
- Installing either collection in this repository or a game's template.
- Building any of it: the build tickets do.
- Other collections: one line each in the report if they came up, no
  more.

## Implementation steps

1. Read both collections at their sources; record commits and licenses.
2. Map each idea to a layer, and say whether it can run on its own.
3. Write the report; ask Nick to sign off; write the tickets he picks.

## Acceptance criteria

- [x] The report names each collection's commit and license, and which
      of Lauren Tan's skills are hers.
- [x] Every idea in the table has a layer, a "runs on its own" answer and
      a cost, or says why none.
- [x] No text of either collection appears in the report or the
      tickets, beyond a skill's name.
- [x] Nick's sign-off is in the completion notes, with the tickets
      written for it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None (research).

## Completion notes

- The report is `docs/research/2925-skills-as-glue.md`. Ten agents
  wrote it:
  - five read the collections at their sources;
  - one mapped the studio;
  - two designed Nick's two picks;
  - one built the table, 81 rows;
  - one checked the rest against the sources.

  Commits read:
  - `mattpocock/skills` `fe3b143d`, MIT;
  - `cursor/plugins` `ee0b0d82` (pstack, MIT per folder);
  - `poteto/noodle`, `brainmaxxing` and `how`, all MIT;
  - `poteto/verification-skill-example`, no license, named only;
  - `garrytan/gstack` `10de133d`, MIT;
  - `affaan-m/ECC` `4adeee67`, MIT, with one CC-BY-SA skill named only.
- **Lauren Tan's.** pstack is hers, though it lives in Cursor's
  repository, and so are noodle, brainmaxxing and how. The ports of
  pstack by others are named in the report's §1 and not used.
- **Nick's sign-off** (`docs/decisions.md`, 2026-12-03, *which of
  others' agent habits the studio's loop takes*):
  - he picked the report's A, B, C, D, E, H, I, J and the edits to open
    tickets;
  - he dropped F (the worker's routine by ticket kind) and G (the
    self-checks): "since this isn't web based I think anything around
    API specifically is unnecessary / and we already have coderabbit
    and I think self checks are token wasters";
  - he chose that a sign-off survives a rebase that leaves the patch
    unchanged.
- **The tickets written for it:**
  - 3735, the question pass in the skills;
  - 3736, question trees as data (A's second half: the skills part has
    no blocker, the data part waits for 3701);
  - 3737, a goal becomes tickets (B);
  - 3738, invariants over a game's rules (C);
  - 3739, the studio's protocols checked (D);
  - 3740, a guard is seen failing (E);
  - 3741, the floor's guards as checks (H);
  - 3742, the loop learns (I);
  - 3743, the skill text lint (J).
- **Edits to open tickets, each marked "From 2925":**
  - 3732: the sign-off now binds to the patch, its *Out* names 3737,
    and Setup items become a checklist;
  - clauses on both sides with 3739: 3572, 3703, 3704, 3705, 3730;
  - with 3738: 3710, 3714;
  - with 3740: 3714, 2055;
  - with 3741: 3719;
  - habits folded in: 3701, 3703, 3705, 3708, 3712,
    3714, 3716, 3719, 3731, 3733, 3513, 3570.

  The report's row 52 (extra reviewers when a diff touches the public
  API) was left out of 3714, by Nick's answer.
- **Deviations:**
  - The ticket's *Out* said other collections get one line each. Nick
    asked in the session for gstack and Everything Claude Code too
    ("study all avenues"), so both are read in full.
  - Pocock's collection has 40 skills, not about 36.
  - The checking agent found phrases in the agents' drafts too close to
    the sources' text, and ids built on the sources' coined words. The
    report rewrites all of them; its words are its own.
  - One research agent wrote a file listing into the worktree against
    its brief (`tanTree.txt`). It was deleted unread and never
    committed.
- Coordinated: no peers (no open session was on an engine ticket
  touching these files).
- Book: none, a research report and tickets; no engine behaviour
  changed.
- Skills: none, no schema, template, format or problem code changed.
- Follow-ups: 3735, 3736, 3737, 3738, 3739, 3740, 3741, 3742, 3743.
