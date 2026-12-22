---
id: "4085"
title: "A new game's own checks stay true as its author adds a picture, a title and text"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["templates/shuyi-default/base", "templates/shuyi-default/stages/top-down-grid/shuyi.ron", "site/tutorial"]
---

# 4085 — A new game's checks stay true as it grows

## Context

Found by the system audit of 2026-12-21, by making a blank game with
`shuyi new` and doing the first things an author does.

- **The first picture breaks a test.** `the_files_load`
  (`templates/shuyi-default/base/crates/game/src/lib.rs:139`) asserts
  that the game has no images. The same assertion is in the ten games of
  `site/tutorial/`, so there are 11 copies. Wurmvor Idle deleted it in
  its first art commit (`dffb174`).
- **The first real title breaks a file of tests.**
  `templates/shuyi-default/base/crates/game/tests/it/main.rs` imports
  `game::title::Title` and checks its rows, its keys and its colours.
  The sound, controls, `check` and session tests are in the same file,
  so an author who replaces the title has to pick them apart. Some of
  them also expect the first screen to be `"title"`.
- **CI promises a check that didn't run.** `check_text` is only in the
  grid stage's `shuyi.ron`. In a blank game `shuyi lint` says "lint: OK"
  with "check-text wasn't run" among its limits
  (`crates/cli/src/contract/lint.rs:207`). The game's CI step is named
  "No key, no screen text in the code, and the rules kept pure"
  (`templates/shuyi-default/base/.github/workflows/ci.yml:80`).

## Nick input

None.

## Scope

**In:**
- `the_files_load` checks only that the files load. The tutorial's steps
  follow: change `site/tutorial/01-new`, then run
  `cargo xtask tutorial-steps --write` (ADR-0168).
- The tests that read `Title` or its rows move to `tests/title.rs`. Its
  header says to replace the file together with the title.
  `tests/it/main.rs` names no title type and no title screen id.
- `check_text` moves to the base's `shuyi.ron`, with `max_literals: 0`.
  The grid part adds only its own `skip`.
- The CI step's name says what `lint` checked. It names the rules' fence
  only where the game has a rules package.
- **Either order with 2850:** if 2850 is done, its check holds
  `site/tutorial/01-new` equal to the template, so change both and run
  it; if not, change both by hand and 2850 finds them equal.
- **Either order with 2543:** if 2543 is done, the template's `check-keys`
  step is gone and only the `lint` step's name changes here; if not,
  2543 removes that step and keeps the name this ticket gives `lint`'s.
- **Either order with 4083:** if 4083 is done, the title is the engine's
  menu, with its tests in `tests/it/main.rs`: move those to
  `tests/title.rs`. If not, 4083 changes `tests/title.rs`.
- **Either order with 3611:** if 3611 is done, its shell part brings its
  own title, so it brings its own `tests/title.rs` too; if not, 3611
  replaces `tests/title.rs` with its title's tests.

**Out (do not do):**
- The title's menu itself: 4083 and 3611.
- What `check-text` and `check-keys` look for.

**Estimated size:** about 350 lines, mostly moved (tests 250, template
and CI 100).

## Acceptance criteria

- [ ] A blank game that gets a PNG, a sound and a text key, and whose
      title is swapped for a menu of its own with `tests/title.rs`
      deleted, passes its own tests.
- [ ] `shuyi lint` on a new blank game doesn't list check-text as not
      run, and a screen text written in its code is a finding.
- [ ] `git grep "images.images.is_empty" -- templates site/tutorial`
      finds nothing.
- [ ] A new grid game's `shuyi.ron` holds one `check_text` part, with the
      grid stage's skip in it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The guard: in CI's `templates` job, the blank game grows as the first
  criterion says and its tests run again. The step also fails when
  `lint`'s limits name check-text. It takes one more `cargo test` of a
  game that is already built.
- The template's plan tests (`crates/cli/src/template/tests.rs`) for the
  merged `check_text`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
