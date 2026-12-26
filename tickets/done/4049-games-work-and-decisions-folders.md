---
id: "4049"
title: "shuyi new gives a game work/ and decisions/ folders, one file per entry, each with a README saying its format"
type: feature
milestone: "Engine: studio"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["crew#3709"]
nick_input: none
completed: 2026-12-19
---

# 4049 — A new game's work and decisions folders

## Context

A request from Shuyi Crew (`AGENTS.md`, *Sibling repositories*;
`write-ticket`, *A request from the game*, its Shuyi Crew paragraph).

1. **The ticket:** crew#3709, in Shuyi Crew's
   [`tickets/`](https://github.com/ibasho-corp/shuyi-crew/tree/main/tickets)
   (`done/` once it lands). It settles two formats, one file
   per entry so parallel sessions add files instead of editing one list,
   and Shuyi Crew's `new`, `list`, `ready` and `check` commands for them.
   Its formats page is Shuyi Crew's `docs/game-items.md`.
2. **The job:** a new game starts with a place for its backlog and its
   decisions, so its sessions write them down from the first day.
3. *(No friction numbers: a request from Shuyi Crew.)*
4. **The generic shape:** two empty folders in the template, `work/` and
   `decisions/`, each with a `README.md` that says what goes there and
   the file's format, in the engine's words:
   - `work/W-NNNN.md`, a work item: a `---` frontmatter of exactly
     `id`, `title`, `blocked_by`, `touches`, `assumes`, `rank`, `model`,
     `effort`, `agents` and `done` (empty while open, the day it
     landed once done; no other status), then a free body (why, steps);
   - `decisions/D-NNNN.ron`, a decision: `id`, `words` (verbatim), `by`,
     `rule`, `scope` (paths and globs; `[]` is the whole game),
     `supersedes`, `standing`, `provisional`.

   The READMEs copy the fields' meanings from crew#3709's page as it
   lands, so a game's reader needs no other repository.
5. **An example from a game that isn't tactics:** a farming game's
   sessions keep "the well refills at dawn" as `D-0004` and "the crop
   calendar screen" as `W-0012`; a platformer's "a jump's apex hangs
   0.25 s" is a decision its items `assumes`.

**ADR-0214 shapes it.** Shuyi Crew is required to develop the engine and
optional to use it, and `cargo xtask check-siblings` fails a template
`shuyi new` writes that names Shuyi Crew or Shuyi Studio. So, where
crew#3709's step 4 asked the engine to write a `shuyi-crew.ron` and lint
the entries in `shuyi check`, this ticket does neither: the READMEs name
no sibling, a game's `shuyi-crew.ron` is Shuyi Crew's to write (its own
follow-up ticket), and the lint is `shuyi-crew check`. The folders are
useful without Shuyi Crew: a plain, one-file-per-entry backlog.

## Nick input

None.

## Scope

**In:**
- `templates/shuyi-default/base/work/README.md` and
  `templates/shuyi-default/base/decisions/README.md`: what goes there, the
  file name, every field and what it means, one example entry each. No
  entry file: a new game's backlog is empty.
- `shuyi new` writes them with the rest of the base template (if it
  writes every file of `base/` already, nothing changes in its code: say
  so in the completion notes).
- The skill pack: where it tells a game's session to keep a backlog or a
  decision, one sentence naming the folders; a sentence that names the
  lint opens "If Shuyi Crew is installed," (`check-siblings`).

**Out (do not do):**
- A `shuyi-crew.ron` in the template, or a flag of `shuyi new` that
  writes one: Shuyi Crew writes it (ADR-0214).
- Linting the entries in `shuyi check`: `shuyi-crew check` does, from
  Shuyi Crew; a second parser here would drift from it.
- The control level and the design brief: crew#3710 asks its own half.
- Footprints of a game's items: 3711.

## Implementation steps

1. Read crew#3709's `docs/game-items.md` on Shuyi Crew's `main` and write
   the two READMEs from it, in the engine's words, naming no sibling.
2. Check that `shuyi new` copies them (a new game in a temporary folder
   has both files); if it filters `base/`, add them.
3. The skill pack's sentence, and the book's page on starting a game if
   it lists what `shuyi new` writes.

## Acceptance criteria

- [x] `shuyi new` in a temporary folder writes `work/README.md` and
      `decisions/README.md`, and no `W-` or `D-` file.
- [x] Each README names every field of its format, as crew#3709's page
      does, and names neither Shuyi Crew nor Shuyi Studio
      (`cargo xtask check-siblings` passes).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): none added, two template files.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the existing `shuyi new` test of the base template's
  files lists the two READMEs.

## Completion notes

- `templates/shuyi-default/base/work/README.md` and
  `decisions/README.md`: what goes there, the file name, every field
  with its meaning from Shuyi Crew's `docs/game-items.md` (crew#3709, on
  `main`), one example entry each (the farming game's `W-0012` and
  `D-0004`; the platformer's jump apex as what items `assumes`), naming
  no sibling.
- `shuyi new` needed no code change: it embeds and writes every file of
  `base/` already. A `shuyi new` into a temporary folder wrote both
  READMEs and no `W-` or `D-` file.
- The game's `AGENTS.md` gains a short *The backlog and the decisions*
  section of one sentence (the folders, and that each README says the format), within its word budget and `tools/context-budget.ron`'s cap, and its `README.md`'s layout table
  two rows.
- Test: `the_engine_template_has_blank_and_grid_and_a_stage_for_grid`
  checks each built-in plan has both READMEs, each naming every field of
  its format, and no entry file; `plans.golden` blessed.
- Deviation: the skill pack had no sentence telling a game's session to
  keep a backlog or a decision, so `shuyi-new-game`'s step 3 gains one,
  and a separate bullet naming the lint, opened "If Shuyi Crew is
  installed," (in its own block: `check-siblings` reads the step's
  "anything else" as a without-Crew branch otherwise).
- `tools/sound-parity/footprint.ron` quotes two of `plans.golden`'s
  `README.md` hash lines; they follow the template README's new hashes.
- The branch is `t4049-work-and-decisions-folders`: the ticket's
  writing PR (#1069) took `t4049-games-work-and-decisions-folders`.

Book: `box-pusher/01-new.md` lists `work/` and `decisions/` among what `shuyi new` writes.
Skills: `shuyi-new-game` step 3 names the two folders.
Templates: none, the template format and the composer are as they were: only the built-in template's test and its golden plans changed.
No break.
Follow-ups: none
Nick input: none
Coordinated: 4235 (#1068 also blesses `plans.golden`; whichever merges second merges main and re-blesses, and keeps `tools/sound-parity/footprint.ron`'s quotes in step)
Coordinated: 4236, 4237 told; no overlap
