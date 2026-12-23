---
id: "4004"
title: "The shuyi-unattended skill: one brief to a finished game with no one to ask, over hours, with state files re-read after each reset"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4002", "4003", "3745", "3481", "3487"]
nick_input: none
completed:
---

# 4004 — The shuyi-unattended skill

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The 12-hour Codex run that started the sprint worked because of a loop
and persistent state files re-read after each context reset, with
"implemented" kept apart from "verified", and scope valves ("a smaller
polished game beats an ambitious unfinished one"). Shuyi's shipped
skills are each about one feature, and the smoke test's agent made 0
MCP calls and read engine source 23 times (evals/smoke/91fefa9b.md).

A shipped skill never needs Shuyi Crew (`AGENTS.md`, *Sibling
repositories*).

## Nick input

`None.`

## Scope

**In:**
- `skills/shuyi-unattended/SKILL.md`, in the skill pack and named in one
  line of `templates/shuyi-default/base/AGENTS.md` (beside 3745's
  pointer). The name and the text never say shuyi-studio or shuyi-crew
  (`cargo xtask check-siblings`, ADR-0248). It covers:
  1. `DESIGN.md` from the brief, with the bar in `play.ron`'s `ship:`
     section (4002);
  2. `PROGRESS.md`, `BUGS.md` and `DECISIONS.md`, re-read at the start
     of every session or compaction;
  3. the loop per item: `docs` before guessing, build, `verify`,
     `monkey` (3479), `tour` (4003) and look at the sheet, `playtest
     --against last --fail-worse` (3481; the first run, with no baseline
     yet, is a plain `playtest`; from another worktree, a `--report` file
     instead of `last`), commit;
  4. decide and record, never ask;
  5. scope valves: a smaller working alternative before abandoning;
  6. stop only when `verify --complete` passes.
- Assets by the deterministic routes only (decision of 2026-12-14):
  recipes (2299), Blender renders (4008), voices through 4006.
- A worked example `check-skills` runs.
- Misses from runs go through 3487's channel into every new game's
  `AGENTS.md`.

**Either order with 3488:** if 3488 is done, step 1 writes the brief, the
assumptions and the looks in `play.ron`'s `request`, `assumptions` and
`looks`, and `DESIGN.md` holds only the prose; if not, step 1 writes them
in `DESIGN.md`, and 3488 moves them.

**Out (do not do):**
- Shuyi Crew's orchestration. Prompts tied to one model.

## Implementation steps

1. Write the skill and its state-file templates under `skills/shuyi-unattended/`.
2. Add the `AGENTS.md` line in the template.
3. Write `example.ron` exercising `verify --complete` and `tour` on a fresh game.

## Acceptance criteria

- [ ] `check-skills` passes with the worked example.
- [ ] `cargo xtask check-siblings` passes: no Shuyi Crew and no Shuyi
      Studio in shipped files.
- [ ] The sprint's dry run's agent writes and re-reads the state files (seen in its log).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

The skills CI job; `check-siblings`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
