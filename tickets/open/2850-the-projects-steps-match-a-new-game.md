---
id: "2850"
title: "The book's project starts from the game shuyi new makes today, and a check keeps step 1 equal to it"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2850 — The book's project starts from the game `shuyi new` makes today, and a check keeps step 1 equal to it

## Context

Found by the docs audit of 2026-11-25. The book's project (the box
pusher, `site/tutorial/01-new` … `10-ship`) begins with `shuyi new
box-pusher --template blank --name "Box Pusher" --no-github`
(`site/content/learn/book/box-pusher/01-new.md`, about line 26), and the
docs map's row for the project says it is updated by a change that
"changes how a game starts (`shuyi new`, the template)". Two changes to
the template since then left step 1 behind, and nothing failed:

- **2225** gave every new game four menu sounds: `files/audio.ron`,
  `files/sfx/*.sfx.ron` and the `sfx` feature of `shuyi-assets` in the
  game crate (`templates/shuyi-default/base/crates/game/`). No step of
  the project has them. Chapter 3 (`assets-and-formats.md`, about line
  43) tells the reader a new game "already has four" sounds, so the book
  contradicts its own project. Step 1's file table
  (`01-new.md`, about line 89) still lists "its words, keys, colors and
  font".
- **3425** writes `created_with` (the template, its version and every
  answer) into a new game's `shuyi.ron` (`keep_created_with` in
  `crates/cli/src/template/compose.rs`). `site/tutorial/01-new/shuyi.ron`
  has none.
- **From 2503 (done):** a new game's `stages.rs` names the game's
  actions (`stages::Action`, `UiAction` in a blank game), its `play`
  line and its `start` screen (in place of `first`), and `lib.rs`'s
  `Data` is `BasicData<stages::Action, stages::Own>`; the title calls
  `stages::play` and `stages::start`. Step 1's `lib.rs`, `title.rs` and
  `stages.rs` still have `UiAction` and `stages::first`.
- **So a reader's own game stops compiling at step 2.** Since 2503 the
  files `shuyi new` writes and the pages' copies differ in code the later
  steps build on. A new game's `lib.rs` and `title.rs` use
  `stages::Action`, `play`, `start` and `crash_record`. Step 2 says to
  replace the whole of `stages.rs` with a file that has `first` and none
  of those. Step 1's title-higher try changes `Rect::new(x, 8, width, 3)`,
  and a new game's line says `Rect::new(x, top, width, 3)`. `git apply
  --check` of `site/tutorial-steps/patches/02-board.patch` on a new game
  fails on `stages.rs`, `title.rs` and `tests/it/main.rs`. (Compared file
  by file in the audit of 2026-12-21, not compiled.)
- Older: step 1's page says `shuyi new` asks only the GitHub question
  (about line 33), while the quick start (`quick-start.md`, about lines
  110–113) says it asks about worked examples first.

The tickets 2225, 2502 and 3425 each checked the quick start and not the
project, so the fix is the check as much as the files.

**From the retro of PRs #838–#941:** 3774 (#911) gave every new game a
`play.ron`, and no step of the book's project has one. This check finds
it, so add the template's to step 1 (carried by `tutorial-steps
--write`); 2881, which waits on this ticket, teaches it at step 9 and
has CI run `verify`.

## Nick input

None.

## Scope

**In:**

- **First, on its own:** one line on step 1's page saying the pages match
  the Codespace's copy of the game for now, not one `shuyi new` makes
  today. The rest of this ticket takes it out again.
- Every step, `01-new` to `10-ship`, gets what a new game has today:
  `files/audio.ron` and the four `files/sfx/*.sfx.ron` as the template
  writes them, the `sfx` feature in its game crate's `Cargo.toml`, and
  `created_with` in its `shuyi.ron`. The steps' `Cargo.lock` files
  follow. **From 2853 (done):** steps 08–10 already have the menu
  sounds as the template writes them (and the push and win sounds, in
  the same `audio.ron` and `files/sfx/`): bring steps 01–07 up to them
  and leave 08–10's audio as 2853 left it. Every step, 01–07 too,
  already has the `sfx` feature in its game crate's `Cargo.toml` and
  the workspace's `shuyi-assets` line, as the template writes them:
  `cargo xtask check-devcontainers` needs the ten steps to resolve one
  set of features (2839).
- Step 1's page: its file table names `audio.ron` and `sfx/`, in one
  line each, linking chapter 3; its words on what `shuyi new` asks match
  the quick start's, and the command it shows is the one a reader runs
  today (with `--no-examples` if the quick start's flow asks the
  examples question).
- **The steps' prose follows the code**, not step 1's table alone:
  - step 1 reads every file line by line, so it covers today's
    `lib.rs`, `title.rs` and `build.rs`, and names the parts a newcomer
    may leave alone (the packed files, the private files);
  - steps 2 and 6 speak of `stages::first`: say what the template's
    `stages.rs` has in its place;
  - step 5 swaps `UiAction` for `Action`; `stages::Action` is there from
    step 1 now, so the swap is one line.
- **The check**: a test (in `crates/xtask`, run by `cargo xtask gates`
  and CI, beside the tutorial's other checks) that runs the `shuyi new`
  of step 1's page, from the command written on the page, into a
  temporary folder with the engine at this checkout, and compares every
  file with `site/tutorial/01-new`. The differences it allows are a short
  list in the check, each with why (the engine's path, `Cargo.lock`,
  anything the reader is told to edit before step 1 ends). A file the
  template adds, drops or changes fails it, naming the file and saying
  to update step 1 and the steps after it.
- `site/tutorial/tries.toml`'s pictures: remade by `cargo xtask
  tutorial-tries` only if a picture changes (sound isn't drawn).
- `docs/README.md`'s row for the project names the check.

**Out (do not do):**

- the push and win sounds and chapter 08's part on them (2853); `shuyi
  sfx` is 2277's (done);
- the wizard's terminal prompts (3423), beyond the words on step 1's
  page;
- checking steps 02–10 against the template file by file: each changes
  the game on purpose. The check covers step 1.

**Either order with 3557:** if 3557 is done, it added a docs rule
`template-tutorial` to `tools/docs-rules.ron` (the template's base asks
for a change to `site/tutorial/01-new`) and gave step 1 the template's
`use shuyi::core::prelude::Made;`: remove that rule when this check
lands, since the check replaces it, and name the check in the docs map's
row; if not, nothing to do (3557 then adds no rule and names this
check). Either way, step 1's import is the template's when this ticket
is done.

**Either order with 4083:** if 4083 is done, the template's title is the
engine's menu and step 1 has it already: keep the two equal. If not, 4083
changes both, and regenerates the later steps.

**Either order with 4085:** if 4085 is done, the template's
`the_files_load`, `tests/title.rs` and `check_text` part have changed, and
4085 changed step 1 with them: the check finds them equal; if not, 4085
changes both and runs this check.

**Either order with 2879:** if 2879 is done, check-imports reads
`site/tutorial`: each deep import step 1's new files copy from the
template needs an entry of `tools/imports.ron` whose `in` covers
`site/tutorial` (as `shuyi::platform::AppInfo` and `shuyi::app` do once
2879 is done), so run `cargo xtask check-imports` and add what it asks;
if not, nothing to do (2879 gives step 1's files their entries, the
template's copies included).

**From 2858 (done):** steps 02–10 are made from `01-new` and a patch
each (ADR-0168). Make this ticket's new-game files once in
`site/tutorial/01-new`, run `cargo xtask tutorial-steps --write`, and
where it stops at a patch that no longer applies, make the change in that
step's folder too and `--record` it; the locks it refreshes are kept with
`--locks` (the `run-gates` skill, *The tutorial's steps*).

## Implementation steps

1. Read `site/README.md` (*The book's order*, the tutorial's build),
   `site/tutorial/01-new`, the template's base part, and
   `crates/xtask/src/exercises.rs` and `tries.rs` for how the xtask runs
   a step.
2. Bring the ten steps' files up to the template, and build and test
   each (as `site/tutorial`'s README says).
3. Write the check, and see it fail on the old step 1.
4. Step 1's page; the map's row.
5. Run the gates.

## Acceptance criteria

- [ ] Every step has `files/audio.ron`, `files/sfx/` with the template's
      four sounds, the `sfx` feature and `created_with`, and builds and
      passes its tests.
- [ ] The check passes, and fails when a file is added to the template's
      base part (shown by a test or in the completion notes).
- [ ] The nine patches of `site/tutorial-steps/patches/` apply in turn to
      a fresh game made with step 1's command, apart from the check's
      listed differences, and the game compiles after each.
- [ ] Step 1's file table and its words on what `shuyi new` asks match
      the template and the quick start.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The check itself, and a unit test of its allowed differences.
- Each step's own tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
