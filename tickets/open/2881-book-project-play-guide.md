---
id: "2881"
title: "The book's project keeps the play guide a new game has: step 1's page names `play.ron`, step 9 writes the box pusher's scenarios and runs `verify`, and CI runs it on every step"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2850"]
nick_input: none
completed:
---

# 2881 — The book's project keeps the play guide a new game has: step 1's page names `play.ron`, step 9 writes the box pusher's scenarios and runs `verify`, and CI runs it on every step

## Context

Found by the retro of PRs #838–#941 (2026-12-14, report 4.2). Since
3774 (#911, 2026-12-13) every new game has a play guide,
`templates/shuyi-default/base/play.ron` (3475, #908, made the format and
`shuyi verify`): what the game is, how it is won and lost, and the
scenarios `cargo shuyi verify` plays and judges. The template's own CI
runs `cargo shuyi verify` after the tests
(`templates/shuyi-default/base/.github/workflows/ci.yml`, line 69), and
the book's chapter 8 says so (`site/content/learn/book/testing.md`,
*The game's scenarios*, lines 408–440: "A game made with `shuyi new` has
a `play.ron` from the start, and its CI runs `cargo shuyi verify`").

The book's project, which starts from that same `shuyi new`, has none of
it:

- no step has a `play.ron` (`site/tutorial/01-new` … `10-ship`; `find
  site/tutorial -name play.ron` finds nothing);
- step 1's page lists "what `shuyi new` wrote"
  (`site/content/learn/book/box-pusher/01-new.md`, the table at lines
  80–91, and the files it leaves out at lines 93–96) and names neither
  `play.ron` nor `verify`;
- step 9, *Test it* (`09-test.md`, which follows chapter 8), teaches the
  scene, a bot, a replay and a frame, and never `play.ron` or `verify`,
  though its scene already gives the facts a scenario reads (`level`,
  `moves`, `won`: `site/tutorial/09-test/crates/game/src/tools.rs`, the
  `scene` anchor, lines 90–106);
- CI's `tutorial` job (`.github/workflows/ci.yml`, lines 732–786) runs
  each step's fmt, Clippy and tests, and not `verify`.

**Why it slipped, and the class:** the docs rule `template-book`
(`tools/docs-rules.ron`, lines 64–72) is satisfied by a change to any of
the book's chapters, its snippets or its project, so #911 changed
chapter 8 and passed. That class, a file the template gains and the
project lacks, is already planned twice: 2850's check keeps step 1 equal
to the game `shuyi new` makes, and 3557 takes `site/tutorial/**` out of
`template-book`'s homes. So step 1's `play.ron` itself is 2850's: its
check fails on a missing template file, so 2850 adds it to step 1
(carried to every step by `cargo xtask tutorial-steps --write`,
ADR-0168). This ticket is what neither check can ask for: the book
teaching the play guide on its own game, and CI playing it, so the
scenarios stay true as each step changes the game (`verify` passes a
game with no `play.ron`, with a limit saying so:
`crates/cli/src/contract/verify.rs`, module doc, line 33; so the CI
step guards the scenarios and each step's file, and 2850's check guards
step 1's file).

## Nick input

None.

## Scope

**In:**

- **Step 1's page.** Its table of what `shuyi new` wrote gets a row for
  `play.ron`: the play guide, what the game is and the scenarios
  `cargo shuyi verify` plays, written in step 9. 2850 is this ticket's
  blocker, so when this ticket starts every step already has the
  template's `play.ron` (2850's check asks for it); if 2850 also wrote
  that row, keep it and match its words. If a step has no `play.ron`
  when you start, 2850 isn't really done: stop and say so.
- **Step 9's play guide.** In `site/tutorial/09-test`, `play.ron`
  becomes the box pusher's:
  - `about`: a sentence or two of what the game is and how it is played
    (in place of the template's placeholder);
  - `win: [Is("/scene/data/won", "true")]`; `lose: []`, since undo
    takes back a stuck push and nothing loses (say so in a `//` comment);
  - the template's scenario "the title opens", kept;
  - a scenario that opens level 1 (`/top_screen` is `board`, its
    `level` and its `moves` as `tools.rs`'s `scene` gives them). Steps
    are actions (`act("Confirm")`, `act("Right")`), never keys: how many
    Confirms open level 1 is in `title.rs` and `levels.rs` (the page's
    scene script, `Enter Enter Right Right`, suggests two);
  - a scenario that plays level 1's shortest winning line, the one
    `solve_keyed` finds and `LineBot` plays (step 9's *A bot*), and
    expects `won` and the line's length in `moves`.
  Each value comes from running `cargo shuyi verify` and
  `cargo shuyi scene --json` on the step, and must agree with what the
  page says; none is copied from this ticket.
- **A test keeps the line in step**, as the grid template's stage does
  (`templates/shuyi-default/stages/top-down-grid/crates/game/tests/stage.rs`,
  `play_ron_plays_the_shipped_stages_shortest_winning_line`, about line
  250): in step 9's `crates/game/tests/tools.rs`, a test reads
  `play.ron` (`include_str!("../../../play.ron")`, as the grid test
  does) and fails, printing the line to write, when its winning
  scenario's steps aren't level 1's solved line.
- **The eval's box pusher:** if `evals/tasks/box-pushing.ron` lists the
  play guide's scenarios under `unmeasured` with 2881, take that entry out
  and add `Verify` to its `checks` in this PR (the eval's tests fail when
  a ticket named there is done). If the task has no such entry, nothing to
  do (4567 adds the check). Its reference is `site/tutorial/10-ship`, which
  has no `play.ron` today.
- **Either order with 3428:** if 3428 is done, chapter 10
  (`10-ship.md`) gets a line naming `cargo shuyi verify --complete`, the
  check of the ship bar that the play guide feeds; if not, nothing to do
  (3428 adds it when it lands after this one).
- **Step 9's page** (`09-test.md`): a section *The play guide*, after
  *A frame* and before *See them catch something*: the file (by the
  `snippet` shortcode, `step="09-test"`), what each scenario checks, how
  it reads the scene's data, `cargo shuyi verify` and its answer, and
  `cargo shuyi verify --guide`; it links chapter 8's *The game's
  scenarios* for the format and adds nothing of it. *See them catch
  something*: see the last bullet of this list. *What you learned*
  names `play.ron` and `verify`. Mark a passage only a newcomer needs
  with the `newcomer` shortcode (`site/README.md`, *Marking a passage*).
- **CI's `tutorial` job** runs `cargo shuyi verify` in each step's
  chain, after `cargo test --workspace --locked` and before the
  `git diff --exit-code`, as a new game's CI does. A step whose
  `play.ron` is missing, or plays no scenario, fails the job: `verify`
  alone passes both with a limit (`verify.rs`, line 33 and lines
  369–370), and 2850's check holds step 1's file only, so a later
  step's patch that drops it would pass `tutorial-steps --check` and
  `verify`.
- Steps 1–8 keep the template's `play.ron` as 2850 put it there (its one
  scenario, "the title opens", holds on each: every step's title screen
  is `title`); step 10 gets step 9's by `cargo xtask tutorial-steps
  --write`.
- *See them catch something* already moves level 1's box against a wall
  and shows `every_level_is_proved_winnable_and_its_line_wins_it` fail:
  extend that same try (`cargo shuyi verify` fails on it too, naming the
  winning scenario) rather than adding a second one.

**Out (do not do):**

- Adding `play.ron` to step 1, and the check that keeps step 1 equal to a
  new game: 2850's (a blocker).
- `template-book`'s homes and any new docs rule for the project: 3557's.
- Chapter 8's text on scenarios: it is right (lines 408–440).
- An exercise in `site/exercises/` or a picture in
  `site/tutorial/tries.toml` for the play guide: not needed; add one
  only if the page's *Check yourself* asks about it.

## Implementation steps

1. Read `site/README.md` (*The book's project*, the `snippet`
   shortcode, *Marking a passage*), ADR-0168, the `run-gates` skill's
   *The tutorial's steps*, `crates/cli/src/contract/verify.rs`'s module
   doc, chapter 8's *The game's scenarios*, `01-new.md` and `09-test.md`.
2. In `site/tutorial/09-test`: write `play.ron` and the test; run
   `cargo test --workspace --locked` and `cargo shuyi verify` there, and
   see the test fail on a wrong line.
3. `cargo xtask tutorial-steps --record 09`, then `--write` (step 10
   follows; where a patch no longer applies, edit that step's folder and
   `--record` it); `--locks` if a lock changed.
4. The two pages.
5. `.github/workflows/ci.yml`'s `tutorial` job; run the chain by hand on
   step 1 and step 10 (`cd site/tutorial/<step> && cargo shuyi verify`).
6. Run the gates (`run-gates`), with `cargo xtask tutorial-steps
   --check`.

## Acceptance criteria

- [ ] Step 1's page names `play.ron` in its table of what `shuyi new`
      wrote.
- [ ] Steps 9 and 10's `play.ron` has the box pusher's `about`, `win`,
      and the three scenarios above, and `cargo shuyi verify` passes on
      every step, 1 to 10.
- [ ] Step 9's test fails, printing the line, when `play.ron`'s winning
      scenario plays another line (shown in the completion notes).
- [ ] Step 9's page teaches the play guide, `verify` and `verify
      --guide`, links chapter 8, and *See them catch something* shows
      them catching a level that can't be won.
- [ ] CI's `tutorial` job runs `cargo shuyi verify` on each step, and
      fails on a step with no `play.ron` or no scenario (shown once by
      hand on a step with its `play.ron` taken out, in the completion
      notes).
- [ ] The completion notes have a `Guard:` line: the `tutorial` job's
      `verify` and its check of each step's `play.ron` (the scenarios,
      on every step) and 2850's check (step 1's file).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Step 9's (and so step 10's) test of the winning scenario's line.
- `cargo shuyi verify` on each step, in CI's `tutorial` job.
- `cargo xtask tutorial-steps --check`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
