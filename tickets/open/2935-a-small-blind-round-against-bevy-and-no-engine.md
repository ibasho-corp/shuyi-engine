---
id: "2935"
title: "Research: one small blind round shows how Shuyi does against Bevy and against no engine named"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 2935 — One small blind round against Bevy and no engine

## Context

Nick set how the engine's success is measured on 2026-11-25
(`docs/decisions.md`, D-2026-11-25.16 to .20): a fresh agent in an empty
folder gets one line, "Make X with Shuyi Engine - link", against the same
line with Bevy, and against no engine named. What counts is the minutes to
a working game, then the friction, then the lines.

No such run has ever been made. The ticket that builds it, 3432, sits
behind four open tickets in a row: 2562, 2572, 2776 and 2787. The only
real-agent runs so far are Shuyi alone: one release smoke test
(`evals/smoke/91fefa9b.md`, 14.8 minutes) and the eval's tic-tac-toe.

3432 builds a harness in CI with images, budgets and a judge that plays.
A first answer needs none of that: the release smoke test's method
(`.claude/skills/release-smoke-test/SKILL.md`) already starts a fresh
session outside the repository and reads its transcript. This ticket runs
nine of those and writes down what happened. It adds no Rust.

## Nick input

**Decision**, asked before anything runs. On 2026-11-25 you put the blind
benchmark after the maze-chase comparison with Bevy, and that is still
four tickets away. A small version needs none of them.

> May a small blind test run now, on your Claude plan? Nine fresh agents
> each make the same small grid game from one line: three told to use
> Shuyi, three told to use Bevy, three told no engine. They run one at a
> time and stop at an hour each. The last such run took 15 minutes, so
> expect about three hours of your plan, nine at the very most.
>
> - **Yes, all nine (recommended).** Three each shows whether a result was
>   luck.
> - **Yes, but three**, one of each. Cheaper, and only a hint.
> - **No, keep the order.** It waits for the maze chase, as you said.

The full benchmark (3432) keeps its own questions. Record the answer in
`docs/decisions.md` (the `ask-nick` skill). On a no, this ticket closes
with nothing run.

## Scope

**In:**
- **One brief**, an original game in one sentence, whose solution isn't in
  this repository (not a box pusher, a snake, tic-tac-toe or a maze
  chase). Proposed: "a turn-based puzzle on a grid of ice, where a fox
  slides until something stops it and must pick up every berry before it
  reaches its den, with five levels and an undo".
- **The prompt:** `Make <brief> with Shuyi Engine -
  https://github.com/ibasho-corp/shuyi-engine`, the same with `Bevy -
  https://bevy.org`, and `Make <brief>`. Then one sentence, the same for
  all: "It must play in a web browser. When it's done, write RUN.md with
  the one command that starts it on this machine."
- **The runs**, by the smoke test's method with three changes: the folder
  is empty (no `shuyi new` first), no MCP server is given, and nothing is
  said about the docs. One model, a 60-minute box, one run at a time, the
  arms in a shuffled order. Nobody helps a run.
- **Per run:** minutes, failed commands, the longest streak of failures,
  whether the web build starts and answers a key, the lines written, and
  what the "none" arm picked.
- **The marks:** a separate agent sees only the running builds, under
  numbers, and marks each against a rubric of about ten items, each taken
  from a phrase of the brief. Nick may play them too.
- **The report**, `docs/research/2935-blind-round.md`: a row for every
  run, losses included, with the versions, the prompts and the limits (one
  machine that already has Rust, one model, three runs an arm).
- Each stumble of a Shuyi run that the other arms didn't have names a
  ticket: an open one, or a new one (`write-ticket`).
- **Either order with 3432:** if 3432 is done, use its briefs and its
  harness and close this ticket with that round's numbers; if not, 3432
  takes this ticket's rubric and what its runs taught.

**Out (do not do):**
- Godot, Unreal or another arm, a CI harness, and follow-up prompts (3432
  and 3433).
- A page on the website. The transcripts and the games stay out of the
  repository.
- `cargo xtask eval-run` on Nick's machine.

## Implementation steps

1. Ask Nick, and record the answer.
2. Write the brief, the rubric and the three prompts in the report before
   the first run, so no result can bend them.
3. Run a first round of three, one per arm. Fix only the method if it
   broke, say so in the report, and start again.
4. Run the rest, then the marks, then the table.
5. Read each Shuyi transcript as the smoke test's §4 does, and file or
   name the tickets.

## Acceptance criteria

- [ ] Nick's answer is in `docs/decisions.md`, given before the first run.
- [ ] The report has a row for every run started, with every number above
  or why it is missing.
- [ ] The prompts differ only in the engine's name and link.
- [ ] The marking agent saw no transcript, no source and no arm's name.
- [ ] Every Shuyi-only stumble names a ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` passes locally.

## Tests required

- None in code. The report gives each prompt and command, so the round can
  be run again.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
