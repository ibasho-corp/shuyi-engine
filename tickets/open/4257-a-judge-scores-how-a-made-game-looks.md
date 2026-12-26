---
id: "4257"
title: "A vision judge scores how an agent's game looks, from the contact sheet, and the first long run is graded again"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4003", "4005"]
nick_input: none
completed:
---

# 4257 — A vision judge scores how an agent's game looks

## Context

The eval grades what a game does: the gates, the web build, and the scene's
data (`crates/xtask/src/eval/grade.rs`). Nothing grades how it looks, though
"looks finished" is the point of the long run (4005). 4005 takes a few
pictures and has no score for them.

4003 gives one picture of a whole game: `shuyi tour`, a contact sheet of
every screen and of each scenario's last frame, with lints for a blank, cut
or low-contrast frame. A model that reads pictures can judge that sheet, if
it is told what to look for and doesn't know who made the game.

This was a part of 4005 until 2026-12-21, when it was split off so that the
first runs needn't wait for the sheet.

## Nick input

None. The judge runs on Nick's plan like the eval itself (D-2026-12-14.14),
a few minutes for each game, and only when a person starts it.

## Scope

**In:**
- **`evals/rubrics/finished-look.md`**: about ten items, each with a mark
  from 0 to 3 and one sentence for each mark. For example: the title reads
  as a title, text is legible on every screen, the player and the goal can
  be told apart from the floor, the screens share one palette, nothing is
  cut or overlaps, no engine placeholder is left. Each item can be judged
  from the sheet alone.
- **A judge's run:** a fresh agent gets the sheet and the rubric. It gets no
  source, no brief, no transcript and no word on who made the game. It
  answers in a fixed JSON shape: each item's mark, and the screen it saw it
  on.
- **`cargo xtask eval-look <game> [--sheet <png>]`** makes the sheet with
  `shuyi tour`, writes the judge's folder (the sheet, the rubric and the
  prompt), and reads the answer back into the run's record: an item missing,
  a mark out of range or a screen that isn't on the sheet is refused. It
  never starts a model.
- **A check of the judge itself**, by hand, in the notes: the sheet of a
  polished example, and the same game with broken pictures. The first must
  score higher, twice in a row. If it doesn't, change the rubric.
- **4005's long run judged:** its sheet made from the kept game, and its
  score kept private with the rest of it (D-2026-12-14.8). If Nick said no
  to that run, the judge's check stands alone.

**Out (do not do):**
- A look score as a gate, or in CI.
- A score on the website: Nick signs each run off first (2885).
- Judging how a game plays. 3432 does that against other engines, and may
  read this rubric's items.
- A judge from a provider that bills by use.

**Estimated size:** about 350 lines (code 150, tests 120, the rubric and
docs 80).

## Implementation steps

1. Write the rubric and try it by hand on the two sheets of the check.
2. `crates/xtask/src/eval/look.rs`: the folder, the prompt and the reader of
   the answer. A record gets an optional `look`, so older ones still parse.
3. Judge 4005's run, and file what the score shows as tickets.

## Acceptance criteria

- [ ] `eval-look` writes a folder with the sheet, the rubric and a prompt
      that names neither the game's maker nor its engine (a test).
- [ ] An answer with an item missing, a mark of 4 or an unknown screen is
      refused, naming it (a test for each).
- [ ] The records already on `eval-results` still parse.
- [ ] The notes give the four scores of the judge's check, and the polished
      sheet beats the broken one both times.
- [ ] 4005's long run is judged, or the notes say why not. Its score is
      given only if Nick has said the run may be shown.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the prompt's words, the answer's reader, and a record without
  `look`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
