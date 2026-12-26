---
id: "3570"
title: "cargo xtask tickets doubt reports blockers the tickets probably miss, pieces two tickets both plan, and blockers that may be false"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3567"]
nick_input: none
completed: 2026-12-03
---

# 3570 — Doubting the declared graph

## Context

The 2027 audit read 4,026 cross-ticket references with agents and found
82 missing blockers, 2 false ones and 8 pieces planned by two tickets.
Only a one-off audit found them. The `write-ticket` skill asks each
author to grep `tickets/open` for every type or function their steps
name (*Check the claims against the code*); this ticket makes that grep
a command anyone can run over the whole backlog. No product the study of
2026-11-28 found infers a missing edge or doubts a declared one.

## Nick input

None.

## Scope

**In:**
- `crates/xtask/src/tickets/doubt.rs` and `cargo xtask tickets doubt
  [--json]` over open tickets, reporting three kinds, each with its
  evidence:
  1. **Uses what another creates.** A ticket *creates* a backticked name
     when a step line says `new`, `add`, `adds`, `write` or `writes`
     before it, and `git grep -w` finds it in no tracked `.rs` file.
     Another ticket that names it, with no path to the creator through
     `blocked_by` and no *Either order with* clause naming it:
     `3561 uses `release_all`, which 3042 creates; no edge`.
  2. **Planned twice.** Two tickets that both create one name.
  3. **A blocker that may be false.** A open blocks B, and none of A's
     created names nor A's predicted paths (3567) appear in B's text or
     predicted footprint: `3561 waits on 3542 but names nothing it makes`.
- Warnings only, never an error: it is a doubt. Not part of a gate.
- The `write-ticket` skill's *Check the dependency chain* says to run it
  for the new ticket.
- **From 2925** (`docs/research/2925-skills-as-glue.md`, row 75), a fourth kind: **a second
  word for one thing.** A ticket that introduces a name for something
  the book's glossary already names, reported with the glossary's
  word.

**Out (do not do):**
- Editing any ticket it doubts: a session that agrees writes the edge in
  a ticket-only PR.
- Running it in CI as a gate: if its precision proves high, a later
  ticket may.

**Estimated size:** about 1,000 lines (code 420, tests 450, docs 130).

**Split:** past 900 lines, split off kind 3 into a new ticket.

## Implementation steps

1. `doubt.rs`: collect created and used names per ticket from the
   Implementation steps.
2. The existence check with one `git grep -w -l` per name, batched.
3. Reachability through `blocked_by` (transitive), and the clause check
   with `find_clauses` from `tickets.rs`.
4. Kind 3 with 3567's `predict` (`tickets::footprint::predict`, done;
   `footprint::read_repo` reads what it needs once for all the tickets).
5. `main.rs`; the skill line; `sync-agent-skills.ps1 -Check`.
6. Run it on `main`; check 20 of its findings by hand and put the count
   that held in the completion notes.

## Acceptance criteria

- [x] On two tickets where one adds `` `foo_bar` `` and the other names
      it with no edge, kind 1 is reported; with the edge, nothing.
- [x] A name that already exists in the code is never "created".
- [x] Two tickets that both add one name are reported as kind 2.
- [x] A blocker sharing nothing with its blocked ticket is kind 3.
- [x] An *Either order with* clause between the two silences kind 1.
- [x] The completion notes give the share of 20 checked findings that held.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`doubt.rs`): each acceptance case on tickets written in the test,
  with the existence check given as a fixed set.

## Completion notes

`cargo xtask tickets doubt [NNNN…] [--json]`
(`crates/xtask/src/tickets/doubt.rs`, its tests in `doubt/tests.rs`)
reads the open tickets and prints, warnings only, the four kinds with
their evidence. `doubts` reads nothing: the tickets as `Open`, the
created names the code has, and the vocabulary. `run` reads the tickets,
3567's footprints (`footprint::read_repo` once, `predict` per ticket,
with no co-change: it guesses areas, not what a ticket makes), one
`git grep -w -o -F` per 100 created names over the tracked `.rs` files,
and `tools/vocabulary.ron`. Over the 683 open tickets it takes about
20 seconds once built, most of it the footprints. The `write-ticket` skill's *Check the dependency chain* runs it
for the new ticket; `tickets/README.md` and the docs map say what it
does and where its vocabulary lives.

**The 20 checked by hand.** On `main`'s tickets (`a8a84501`) it printed 21
doubts, and I checked all of them: **6 of 21 held** (29%).
- Kind 1, 18 doubts, 5 held: 2299 uses `Dir8` (2117), 2334 uses
  3230's `Widget` contract, 2507 sends the `DebugBack` 2357 makes, 3015
  fills 3231's `WindowFacts`, 3122 and 3107 both plan `WorldPick`. The
  13 misses: 10 are one name meaning two things in two tickets (`Hex`
  twice, `Meter` twice, `Alert`, `Patrol`, `Curve` named to say it is
  2122's, `Motion` in the game's code, `max_steps`, `add_session`), 2
  are mentions (2361's "`CommandDriver` (parked) can use it too", 2107's
  remark on 2705's `UnitId`), and 1147 already says what it does whether
  2123 is done or not, in prose the clause reader doesn't read.
- Kind 2, 1 doubt, 0 held: 3230's `Widget` (`shuyi_ui`) and 3418's
  (`crates/cli`, a contract's hints) are two types in two crates.
- Kind 3, 1 doubt, 0 held: 3325 waits on 3079 by ADR-0136's order (the
  macroquad replacement waits for quad-snd's), which no ticket text
  carries.
- Kind 4, 1 doubt, held: 2714's `AiPlayer` is a bot.
3596 takes on the largest class, one name for two things.

Deviations:
- **Any clause silences, and an edge either way.** The ticket silenced
  kind 1 only by an *Either order with* clause. On the first run, most
  kind 1 and every kind 2 doubt was between two tickets tied by another
  of `find_clauses`' forms ("if 3037 is done, …"), each of which says
  what to do either way; and a creator that waits on the ticket naming
  its name comes after it, so an edge would be a loop. Both now settle
  kinds 1 and 2 (`settled`). The first run printed 121 doubts, 41 of
  kind 1, 6 of kind 2 and 74 of kind 3.
- **Kind 3 counts the blocker's id.** A blocked ticket whose text names
  its blocker by id says what it takes from it: 73 of the 74 first kind
  3 doubts were such, the blocker's work named in words no backticked
  name carries (1125's "a camera (1120) with damped follow").
- **What a ticket names** is read from its **In** list, steps, criteria
  and tests, not from its steps alone: a name in a criterion is used as
  much as one in a step. Its Context and **Out** list are left out: they
  say what other tickets do.
- **A name** is an identifier with an `_` or a capital, of three letters
  or more and not a short all-capital word (`NNNN`): a lone lower-case
  word (`predict`) is too often English. Only the words between a verb
  and a name that `FILLER` lists keep the verb's force, so "add a test
  for `foo`" creates nothing.
- **Kind 4's vocabulary is a list, not an inference.** Which word is a
  second word for a glossary word is meaning, which the text doesn't
  carry, so `tools/vocabulary.ron` lists them, each checked to be a word
  of the glossary (a test over the file is the guard). The seeds are
  words that mean the glossary's thing and nothing else here; "golden
  file", "playback" and "string id" were left out after the run, each
  meaning something else in the tickets that say it.
- **Optional ids:** `tickets doubt 3561` prints only the doubts naming
  3561, which the skill's line uses for a new ticket.

Size: about 1,050 counted lines, past the 900 of the ticket's
**Split**; kind 3 was finished and tested before the count, so it stays
(work-ticket §3, *a split keeps finished work*).

Coordinated: no overlap with 3518, 3351 or 0537's sessions (told; 0537
edits other functions of `main.rs`).

Book: none, no public item of the engine changed: `xtask` ships nothing.
Skills: none, no schema, template, format or problem code changed; the
repository's own `write-ticket` skill has the new line.
Guides: none, no direction, module or move.

No break.

Follow-ups: 3596
