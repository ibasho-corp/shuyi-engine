---
id: "4553"
title: "A skill's Worked example section says what its example does: the balance-bots skill stops naming a removed command, and check-skills finds the next one"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["skills/shuyi-balance-bots/SKILL.md", "crates/cli/src/skills.rs"]
---

# 4553 — A skill's Worked example section says what its example does

## Context

Found by the audit of 2026-12-22. The last section of
`skills/shuyi-balance-bots/SKILL.md` (lines 352–361) says of its example:
"`bots 5` plays it; `playtest` answers `SH3001`; then the rules get a
`Determinize`". Neither holds:

- There is no command `bots`. ADR-0088 removed it, and a test asserts that
  no MCP tool has the name (`crates/cli/src/mcp/tests.rs:32`).
- `example.ron`'s first step is `playtest --tries 5`, and it expects the
  run to pass with one entrant, `random`, and no checks. `SH3001` is nowhere
  in the file.

The same skill's step 1 (lines 33–42) is right: a new grid game already has
a playtest plan. An agent that trusts the last section runs a missing
command, or thinks that a new game has no plan.

`check-skills` passes it. `commands_in` (`crates/cli/src/skills.rs:767`)
reads only the word after `shuyi`, and `codes_in` (line 789) checks that a
code exists, not that the example meets it. No earlier ticket fixed this
class: the section was right until the command went, and nothing ties a
section to its script.

## Nick input

None.

## Scope

**In:**
- The section, rewritten from `example.ron`.
- **Either order with 4518** (the example's bots get their own luck, and it
  gains a replay and an autobalance run): if 4518 is done, the section
  tells those steps too; if not, nothing to do (4518 adds them).
- A rule in `check_skill` for a skill that has a worked example: **each
  problem code named under the heading *Worked example* is in one of the
  skill's `example*.ron` files.** Today's sections were compared by hand:
  `SH3001` here is the only code that isn't, so the rule starts with one
  failure and no exception.
- A second rule on the same section: an inline code span of two words or
  more whose first word is lowercase letters, digits and `-` starts with a
  command of `shuyi`, or with `cargo`, `git` or `shuyi`. On today's sections
  only `bots 5` fails it, by reading them. If it needs an exception, leave
  it out and keep the first rule alone; say so in the notes.

**Out (do not do):**
- Reading links with a Markdown parser: 2567.
- The copies made without examples, as a property: 4026.
- Checking any other section's prose.

## Implementation steps

1. The two rules in `check_skill`, each reported with the file and the line,
   and the numbered list in `check`'s docs. Use `split_code` for the spans,
   which joins one that wraps.
2. **Skip a skill with no example files**: `shuyi-stage-field`, `-animate`,
   `-net` and `-import-art` have a section and no script, and a game made
   with `--no-examples` holds copies whose scripts were left out
   (`Skill::left_out_examples`).
3. See `check-skills` fail on the pack, then rewrite the section: the game's
   own random bot plays 5 tries with no checks; then the rules get a
   `Determinize`, the stage a plan of two bots and `playtest.ron` their
   bands; 20 tries put both rates in their bands. The rest of the section is
   right and stays.
4. Raise the skill's version. Name the rules in the docs of the
   `check-skills` command where its other rules are.

## Acceptance criteria

- [ ] Every command and code the section names is in `example.ron`, in the
      order the section tells them.
- [ ] Guard: `check-skills` fails, with file and line, on a skill whose
      *Worked example* names a code that its example files lack.
- [ ] The pack passes `cargo shuyi check-skills skills`, and so does its
      copy without examples.
- [ ] A project's own skill with no *Worked example* heading gets no new
      problem.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`crates/cli/src/skills/tests.rs`): a code in the section and in
  `example.ron`; one in `example-x.ron` only; one in neither; a code named
  outside the section; a skill without example files; the same pack through
  `without_examples`.
- Unit, for the second rule: a known command, `cargo clippy`, a removed
  command, a span of one word, and a span that wraps.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line, a `Guard:` line, and a
`Behaviour:` line, as a game's own skills are checked too.)*
