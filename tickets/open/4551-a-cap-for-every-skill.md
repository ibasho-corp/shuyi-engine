---
id: "4551"
title: "Every shipped skill has its own size cap, and the skills a first game reads keep their rare parts in files read on demand"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4509"]
nick_input: none
completed:
touches: ["tools/context-budget.ron", "crates/xtask/src/context.rs", "skills/**"]
---

# 4551 — Every shipped skill has its own size cap

## Context

Found by the audit of 2026-12-22. An agent loads a `SKILL.md` whole, and it
stays in its context for the rest of the session.
[ADR-0220](../../docs/adr/0220-a-byte-budget-on-what-agents-read-whole.md)
caps only the largest one. `game()` (`crates/xtask/src/context.rs:386`)
takes the `max_by_key` skill, and prints the pack's total without a cap. So
every other skill can grow up to 23,100 bytes with no word from a check, and
they do: the 17 skills of a grid game were 194,330 bytes when the budget was
written, and are 240,364 now (measured with `wc -c`, 2026-12-22). The only
other limit is `MAX_LINES`, 500 lines (`crates/cli/src/skills.rs`).

What a first game reads (bytes, measured the same day; the last two from a
count of 100-character windows, so a little low):

| Skill | Bytes | A part for a rare task |
| ----- | ----: | ---------------------- |
| `shuyi-test` | 17,505 | *Proving a level winnable* (lines 264–312); step 9, a build running in its window (229–258) |
| `shuyi-screen` | 17,369 | a picture the skin paints while the game runs, and *A frame shown small* (188–237); *A file the player keeps* (268–287) |
| `shuyi-input` | 16,801 | *A game that takes no controller* (261–283); the worker reads the rest and chooses |
| `shuyi-new-game` | 16,200 | installing by hand on Windows, and a bare Linux container (69–95); moving the engine's pin (32–43) |
| `shuyi-stage-grid` | 13,600 | none |

The one recorded smoke run read stage-grid, input and screen, about 47,800
bytes, and then took 85 turns (`evals/smoke/91fefa9b.md`).

**The gain, estimated:** the five go from about 81,500 bytes to about
66,000. At four bytes a token that is about 3,900 tokens less in the context
of a first game. No time is claimed: repeated context is normally cached,
and an agent that needs a moved part pays one more read. The lasting part is
the cap.

## Nick input

None.

## Scope

**In:**
- `tools/context-budget.ron`: `game.largest_skill` becomes `game.skills`, a
  map from each skill's name to its most bytes. Each is held by `check_cap`
  as the capped files are (3989): over it fails only the branch that grew the
  skill, more than 5 % above its size warns, and a raise says why in a new
  comment line on its row.
- The rows cover every skill in `skills/`, the two modules' too, read from
  the folder. A skill with no row, and a row with no skill, are errors that
  name the line to write.
- The check's table lists each skill with its bytes and cap, and the total.
- Reference files for the parts in the table above, moved and not reworded.
  `SKILL.md` links each with the task that needs it ("to prove a level can
  be won, read …"), not its topic.
- An amendment to ADR-0220 §1.
- **Either order with 4552:** if 4552 is done, `shuyi-screen` has a section
  *A menu*: it stays in `SKILL.md`. If not, nothing to do: 4552 writes the
  section without growing the file.

**Out (do not do):**
- `shuyi-dialogue`: 4509, done before this.
- Splitting `shuyi-ship`, `shuyi-balance-bots` and `shuyi-perf`: read late
  and once. Their caps stop their growth.
- One flat cap for all: 13 of the 19 skills are over 10,000 bytes.
- The skills of this repository (`.claude/skills/`): 3972 cuts
  `work-ticket`.
- Deleting *When to use it* and *When not to*.

**Estimated size:** about 900 lines (code 120, tests 130, docs 650, most of
them text that moves and is counted twice).

## Implementation steps

1. The budget's new shape, `game()` and its tests, with every cap at
   today's size. Keep the check in `check-context --game`: its inputs are
   code, and CI's `checks` job runs it (ADR-0236).
2. One skill at a time, in the table's order: move the parts, link them,
   raise the skill's version, lower its cap to the number the check prints.
3. `shuyi-new-game` keeps the install lines themselves: `cargo xtask
   check-install` reads them in its `SKILL.md`
   (`crates/xtask/src/install_lines.rs:63`).
4. `check-skills`, and the four skills' worked examples.

## Acceptance criteria

- [ ] `cargo xtask check-context --game` fails, naming the skill, when any
      one skill passes its cap, when a skill has no row, and when a row
      names no skill.
- [ ] `shuyi-test`, `shuyi-screen`, `shuyi-input` and `shuyi-new-game` are
      each at most 14,000 bytes, and nothing they taught is gone.
- [ ] The notes give each of the four sizes before and after, and the
      pack's total.
- [ ] `shuyi docs` still finds each moved part: one query a part, in the
      notes, with its rank before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new rows on a fixture pack: under, over, a loose cap, a missing
  row, a row for no skill.
- Integration: the worked examples of the four skills; `check-skills` on the
  pack.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
