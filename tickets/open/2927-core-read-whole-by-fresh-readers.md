---
id: "2927"
title: "shuyi-core read whole by readers with no context"
type: research
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2927 — shuyi-core read whole by readers with no context

## Context

An outside review (2026-12-16) found the core's code careful line by
line. It then pointed out that "nobody has read this code as a whole",
and advised a person's review of the core before more is built on it.
4216 asks Nick about the person. This ticket
is the part agents can do now, at no cost.

At `91ee7e46e`, `crates/core` has 29,798 lines: 16,172 of code and
13,626 in test files (`tests.rs` beside a module, and `tests/` with
`golden.rs`, `constructors.rs`, `schemas.rs`). Code lines by module:
bots 4,800 (behind the `bots` feature, ADR-0173), story 1,346, path
908, fx 904, search 873, grid 833, threat 824, ease 690, rng 688, tick
629, arena 538, sequence 513, quest 447, hash 435, made 347, timer 224,
angle 180, save 177, toy 169, history 161, turn 116, perspective 87,
text 81, character 13. The rest is `lib.rs` and its `prelude`
(`crates/core/src/lib.rs:170`).

What has read it so far:

- **Sweeps, each with one prompt.** The sweep in `0ee43023a` filed
  2188, 2190, 2191 and 2195–2199 on the core: invariants, speed and
  duplication. 2191 found that a loaded `SimRng { state: 0, inc: 0 }`
  returns 0 forever.
- **Retros**, each over a window of PRs (the `retro` skill).
- **Mutation testing** of each PR's changed code. The weekly full run
  has never finished (3553), so no mutation score exists for the whole
  crate.

No reader has gone through the crate start to end and asked whether it
hangs together. For example: whether the bots, a third of its code,
belong in the core; whether the surface a game has to learn is as small
as it can be; whether what `lib.rs` promises is what the code does; and
whether a newcomer could follow it.

**What this is not.** An agent reading agent-written code is not the
person's review the outside reviewer asked for, and the report says so
in its first lines. What it can do cheaply is find what a whole read
finds, before the API is published, and leave a person a map, so their
hours go to judgment.

**Either order with 4216:** if it is done,
read its Q1 answer for this ticket's milestone and for which findings
join the release, and its Q2 answer for who reads the brief; if not,
file each finding that breaks the public API `After MVP`, with a line
naming that decision, and write the brief for a person anyway (the
decision's PR moves the tickets as Nick answers).

## Nick input

None.

## Scope

**In:**
- **Fix the revision.** Record the commit read and the line counts per
  module, code and tests apart (the `git ls-files` counts above).
- **Five readers**, each a fresh subagent with no part of this
  session's context (not a fork), briefed the way the `retro` skill
  briefs its reviewers. Each one is given only `crates/core/`
  (`Cargo.toml`, `src/`, `tests/`). It is not given tickets, ADRs,
  `AGENTS.md` or `docs/decisions.md`, so it reads as an outsider would.
  Each reads `src/lib.rs` and the `prelude` first, then every file of
  its lens whole, and enough of the rest to judge how its lens fits in.
  The lenses:
  1. **The surface a game learns:** every `pub` item and re-export at
     the root and in the `prelude`; two ways to do one thing; names;
     what `lib.rs`'s docs promise against what exists; items no code
     outside the core uses (`grep` over `crates/` other than core,
     `examples/`, `templates/`, `skills/`).
  2. **Numbers, randomness and determinism:** `fx`, `angle`, `rng`,
     `hash`, `arena`, `tick`, `timer`, `ease`. Overflow, rounding,
     `usize` width (wasm32 against 64-bit), iteration order, anything
     that could differ between two machines.
  3. **The grid kit and the solver:** `grid`, `path`, `search`,
     `threat`, `turn`, `history`, `perspective`. Correctness at the
     edges, worst-case cost, and what a grid game can't express.
  4. **Stories and saves:** `story`, `sequence`, `quest`, `text`,
     `character`, `save`, `made`. What a save holds, its versions, and
     what loads without its invariants.
  5. **The bots** (`bots`, feature `bots`): whether they belong in the
     core or in a crate of their own, what they couple to, and what
     they cost a game that turns them off.
- Each reader returns findings: `path:line`, what it found, why it
  matters to a game, and a kind (bug, design or docs). It also returns
  a list of questions only a person's judgment can answer.
- **A skeptic pass:** a sixth fresh subagent checks each finding
  against the code, then against `docs/adr/` and `tickets/` (open and
  done). Each finding gets one verdict: confirmed; already ticketed
  (the id); intended by an ADR (the ADR, and whether the code says
  why: if not, it becomes a docs finding); or wrong (why).
- **The report**, `docs/research/2927-core-read.md`. Its first
  paragraph says agents read the crate, not a person, and names the
  revision. Then: a table of module, lines and reader; the findings
  table with each verdict and its ticket; and a section *For a person
  reading it next* with a reading order, a map of the modules and their
  `use crate::` edges, the machine checks that already hold (the
  `forbid(unsafe_code)` and float ban at `lib.rs:82-84`,
  `tools/layers.ron`, the property tests, `tests/golden.rs`, the fuzz
  targets that reach the core, the per-PR mutation check), and the
  readers' questions only a person can answer.
- **Tickets** for each confirmed finding no open ticket covers, written
  with `write-ticket`, one ticket per module's findings (as 3531 groups
  seams). A ticket whose fix changes the public API says so in its
  Scope and is filed as the *Either order* clause above says.

**Out (do not do):**
- Fixing anything: the tickets filed here do that.
- Crates other than `shuyi-core`.
- Hiring or briefing a person: 4216 and the
  ticket its answer writes.
- Filing again what 2188, 2190, 2191, 2195–2199, 2166 or 2167 already
  plan: the skeptic records their ids.
- Running mutation testing (CI only, `AGENTS.md`).

## Implementation steps

1. Record `git rev-parse HEAD` and the per-module counts: `git ls-files
   crates/core | grep '\.rs$'`, test files apart.
2. Brief and start the five readers as *Scope* says, with the lens
   files named and the rule "read nothing outside `crates/core/`
   except to grep for uses of an item".
3. Merge their findings into one list and remove exact duplicates.
4. Start the skeptic with the list, the code, `docs/adr/` and
   `tickets/`. Keep its verdict and evidence on each line.
5. Write the report. Add it to `docs/research/` per the docs map's
   research row (`docs/README.md`).
6. File the tickets (`write-ticket`; numbers with `cargo xtask next-id
   ticket <block>`, one call per block), and run `cargo xtask tickets
   doubt` on each.
7. Put each new ticket's id in the report's findings table.

## Acceptance criteria

- [ ] `docs/research/2927-core-read.md` exists, and its first paragraph
      says agents read the crate and no person did, and names the
      revision.
- [ ] Every `.rs` file under `crates/core/src` that is not a test file
      appears in the module table with its reader.
- [ ] Every finding has a `path:line`, a kind and one of the four
      verdicts with its evidence.
- [ ] Every confirmed finding names a ticket, new or already open.
- [ ] *For a person reading it next* has the reading order, the module
      map with its `use crate::` edges, the list of machine checks with
      where each lives, and the readers' person-only questions.
- [ ] Each ticket whose fix changes the public API says so, and is
      filed as the *Either order* clause says.
- [ ] `cargo xtask ticket-lint` passes with the new tickets.
- [ ] The completion notes have a `Book:` and a `Skills:` line saying
      why neither changes.
- [ ] `gates --fast` passes.

## Tests required

- None (research). The ticket lint and the docs checks cover the files
  it adds.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
