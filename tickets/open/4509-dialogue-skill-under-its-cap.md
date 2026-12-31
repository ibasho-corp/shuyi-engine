---
id: "4509"
title: "The dialogue skill is back under the reading budget, and the docs search finds a section that moved into a skill's references"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["skills/shuyi-dialogue/**", "crates/cli/src/contract/docs/corpus.rs"]
---

# 4509 — The dialogue skill is back under the reading budget

## Context

Found by the audit of 2026-12-22. `tools/context-budget.ron` caps the
largest `SKILL.md` of a new grid game at 23,100 bytes
([ADR-0220](../../docs/adr/0220-a-byte-budget-on-what-agents-read-whole.md)).
`skills/shuyi-dialogue/SKILL.md` is 24,021 bytes (measured with `wc -c` on
2026-12-22). A grid game holds that skill: `with_skills`
(`crates/cli/src/template/compose.rs:1094`) copies every skill but the
modules', and dialogue is no module.

So `cargo xtask check-context --game`, a step of CI's `checks` job
(`.github/workflows/ci.yml:329`), should warn on this tree: since 3989, a size
over its cap is an error only on a branch that grew the text (`check_cap`,
`crates/xtask/src/context.rs`). This was read from the code, not run.
**The worker confirms it first**, from `main`'s last `checks` job or by
running the command.

Two sections of the file are for rare tasks and stand alone:

- *A scene inside a sequence* (lines 287–374);
- *A preview for your writer* (lines 400–448).

They are 137 lines, about 6,600 bytes at the file's average line (an
estimate). An agent that writes a talk reads both today and needs neither.

**Moving them has a cost to remove first.** The docs search cuts a
`SKILL.md` at its headings, but takes each other `.md` file of a skill as
one chunk (`skill_chunks`, `crates/cli/src/contract/docs/corpus.rs:622`). A
long reference file is one long chunk with no anchor, which BM25 ranks
lower. So text moved into `references/` gets harder to find.

## Nick input

None.

## Scope

**In:**
- `references/sequences.md` and `references/preview.md` in the dialogue
  skill, holding the two sections with no words lost.
- In `SKILL.md`, two lines in place of each: the task that needs the file,
  and the link.
- `skill_chunks` cuts a reference file at its headings too, titled
  `<skill>: <the file's heading>`, with anchors.
- The cap follows by the 5 % rule. The next largest skill is
  `shuyi-ship`, 21,992 bytes, whose highest cap is 23,100, so the number
  probably stays.

**Out (do not do):**
- A cap for each skill, and splitting the other skills: 4551.
- Changing what the two sections teach.
- Story variables and quests: they stay where they are.
- Raising the cap.

## Implementation steps

1. Confirm the failure, and put its output in the notes.
2. `skill_chunks`: read a reference file's `# ` heading and `sections`, as
   it does for `SKILL.md`. `shuyi-dialogue/references/quests.md` and
   `shuyi-balance-bots/references/autobalance.md` change with it.
3. Move the two sections. Follow each mention of them with a search for
   their headings in `skills/`, `site/` and `docs/` (none was found outside
   `tickets/done/` on 2026-12-22).
4. Raise the skill's `metadata.version`.
5. Run `cargo shuyi check-skills skills`, `cargo xtask check-context --game`
   and the dialogue skill's two worked examples (`cargo xtask
   skill-examples`).

## Acceptance criteria

- [ ] `cargo xtask check-context --game` passes with `largest_skill` not
      raised.
- [ ] `skills/shuyi-dialogue/SKILL.md` is at most 18,500 bytes.
- [ ] Every paragraph and code block of the two sections is in the new
      files.
- [ ] `shuyi docs event sequence` and `shuyi docs dialogue preview` name the
      new files, with an anchor when the answer is under a heading.
- [ ] Guard: a test of `skill_chunks` that a reference file with two
      headings gives a chunk for each. The size's guard is
      `check-context --game` itself; the notes say how a skill over the cap
      got onto `main` past it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `skill_chunks` on a pack with a reference file of two headings, and
  on one with none.
- Integration: the skill's two worked examples, and `check-skills`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
