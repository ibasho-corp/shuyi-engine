---
id: "2850"
title: "The book's project starts from the game shuyi new makes today: step 1 is made from the template, not copied by hand"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2850 — The book's project starts from the game `shuyi new` makes today: step 1 is made from the template, not copied by hand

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
project. The cause is that step 1 is a second, hand-written copy of the
template. Steps 02–10 are already made from it by `cargo xtask
tutorial-steps` (ADR-0168), and CI's `checks` job runs its `--check`. So
the fix is to make step 1 there too, and that check is the guard.

What makes that possible, and what is in the way (read from the code):

- `shuyi_cli::contract::new::plan` returns the game `shuyi new` would
  make with no file written, and `tutorial_steps.rs` is already built
  with xtask's `engine` feature, which has `shuyi-cli`.
- Step 1 leaves files out on purpose, and its page says so (`01-new.md`,
  about lines 92–99): `AGENTS.md`, the skills, the workflows, `work/`,
  `decisions/` and `README.md`. It also has no `CLAUDE.md`, `clippy.toml`,
  `rustfmt.toml`, `rust-toolchain.toml`, `.devcontainer/`, `scripts/` or
  `files-src/`, which the page doesn't say.
- Step 1 has 15 pairs of `// ANCHOR:` comments that the page's `snippet`
  calls read, in `build.rs`, `keymap.ron`, `lib.rs`, `title.rs`,
  `tests/it/main.rs` and `shuyi.ron`. The template has none.

**From the retro of PRs #838–#941:** 3774 (#911) gave every new game a
`play.ron`, and no step of the book's project has one. The made step 1
has it; 2881, which waits on this ticket, teaches it at step 9 and has CI
run `verify`.

Amended 2026-12-22 (audit): step 1 becomes output of `tutorial-steps`,
made from the template, in place of a hand copy with a test comparing the
two.

## Nick input

None.

## Scope

**In:**

- **First, on its own:** one line on step 1's page saying the pages match
  the Codespace's copy of the game for now, not one `shuyi new` makes
  today. The rest of this ticket takes it out again.
- **Step 1 is made, not written.** `tutorial_steps::make` starts from
  `contract::new::plan`, given the `shuyi new` command read from step 1's
  page and the engine at this checkout. Then:
  - it takes out a declared list, `LEFT_OUT`, each entry with why: the
    page's list and the tool-only files above;
  - it writes the engine's path as the relative one the steps use;
  - it applies `site/tutorial-steps/patches/01-new.patch`, which only adds
    the `ANCHOR` lines. `steps()` refuses a patch of that name today.

  `--write` then writes `01-new` like the other steps, `--check` compares
  it like them, and `--record 01` writes its patch. `pr-size` counts
  `01-new` as generated.
- **An ADR amends ADR-0168** (§1, "`01-new/` is written by hand", §4 and
  §7), with the `write-adr` skill.
- **Where the check runs:** the local gate's filter
  (`touches_tutorial_steps`, `crates/xtask/src/gates.rs`) takes in
  `templates/`, and so does the `tutorial-steps` row of
  `crates/xtask/src/workflows/reuse.rs`.
- Every step, `01-new` to `10-ship`, has what a new game has today:
  `files/audio.ron` and the four `files/sfx/*.sfx.ron` as the template
  writes them, `play.ron`, the `sfx` feature in its game crate's
  `Cargo.toml`, and `created_with` in its `shuyi.ron`. The steps'
  `Cargo.lock` files follow. **From 2853 (done):** steps 08–10 already
  have the menu sounds as the template writes them (and the push and win
  sounds, in the same `audio.ron` and `files/sfx/`): bring steps 01–07 up to them
  and leave 08–10's audio as 2853 left it. Every step, 01–07 too,
  already has the `sfx` feature in its game crate's `Cargo.toml` and
  the workspace's `shuyi-assets` line, as the template writes them:
  `cargo xtask check-devcontainers` needs the ten steps to resolve one
  set of features (2839).
- Step 1's page: its file table names `audio.ron` and `sfx/`, in one
  line each, linking chapter 3; its list of what the book's copies leave
  out names all of `LEFT_OUT`; its words on what `shuyi new` asks match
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
- `site/tutorial/tries.toml`'s pictures: remade by `cargo xtask
  tutorial-tries` only if a picture changes (sound isn't drawn).
- `docs/README.md`'s row for the project, `site/README.md` and the
  `run-gates` skill's `reference/tutorial.md` say step 1 comes from the
  template: a template change ends with `cargo xtask tutorial-steps
  --write`, and `--record` for a step whose patch stops applying.

**Out (do not do):**

- the push and win sounds and chapter 08's part on them (2853); `shuyi
  sfx` is 2277's (done);
- the wizard's terminal prompts (3423), beyond the words on step 1's
  page;
- `ANCHOR` comments in the template: every new game would carry them;
- the pages against each step's code, a line that a page neither shows
  nor links (2898 does it, after this).

**Either order with 4559:** if 4559 is done, the template's `lib.rs`
names its files with `shuyi::game_files!`, its `build.rs` is one call and
`made()` is `game().made()`: step 1 takes the same; if not, 4559 changes
step 1 with the template and runs this check.

**Either order with 3557:** if 3557 is done, it added a docs rule
`template-tutorial` to `tools/docs-rules.ron` (the template's base asks
for a change to `site/tutorial/01-new`) and gave step 1 the template's
`use shuyi::core::prelude::Made;`: remove that rule, since
`tutorial-steps --check` replaces it, and name that check in the docs
map's row; if not, nothing to do (3557 then adds no rule and names this
check). Either way, step 1's import is the template's when this ticket
is done.

**Either order with 4083:** if 4083 is done, the template's title is the
engine's menu and step 1 has it already: the made step 1 keeps it. If not,
4083 changes the template and runs `tutorial-steps --write`.

**Either order with 4085:** if 4085 is done, the template's
`the_files_load`, `tests/title.rs` and `check_text` part have changed, and
the made step 1 has them; if not, 4085 changes the template and runs
`tutorial-steps --write`.

**Either order with 2879:** if 2879 is done, check-imports reads
`site/tutorial`: each deep import step 1's files get from the template
needs an entry of `tools/imports.ron` whose `in` covers
`site/tutorial` (as `shuyi::platform::AppInfo` and `shuyi::app` do once
2879 is done), so run `cargo xtask check-imports` and add what it asks;
if not, nothing to do (2879 gives step 1's files their entries, the
template's copies included).

**From 2858 (done):** steps 02–10 are made from `01-new` and a patch
each (ADR-0168). With step 1 made from the template, run `cargo xtask
tutorial-steps --write`, and where it stops at a patch that no longer
applies, make the change in that step's folder too and `--record` it; the
locks it refreshes are kept with `--locks` (the `run-gates` skill, *The tutorial's steps*).

## Implementation steps

1. Read `site/README.md` (*The book's order*, the tutorial's build),
   `site/tutorial/01-new`, the template's base part, ADR-0168,
   `crates/xtask/src/tutorial_steps.rs` and `contract::new::plan`
   (`crates/cli/src/contract/new.rs`).
2. Compare the plan with today's `01-new` file by file, and settle
   `LEFT_OUT`. The template's `shuyi.ron` names `files-src/` and
   `README.md` in its `font_atlas`, which today's step 1 has no part of:
   check that no command the book runs in a step reads them.
3. Make step 1 from the plan, `LEFT_OUT`, the path and `01-new.patch`; see
   `--check` fail on the old step 1.
4. `--write`; carry the change into each step whose patch stops applying,
   and `--record` it. Build and test each step (as `site/tutorial`'s
   README says).
5. The gate's filter, the `reuse.rs` row, `pr-size`, the ADR.
6. The steps' pages; the map's row and the other docs.
7. Run the gates.

## Acceptance criteria

- [ ] Every step has `files/audio.ron`, `files/sfx/` with the template's
      four sounds, `play.ron`, the `sfx` feature and `created_with`, and
      builds and passes its tests.
- [ ] `cargo xtask tutorial-steps --check` passes, and fails after a line
      of the template's `title.rs` changes, naming `01-new` and `--write`.
- [ ] A new file in the template's base that is not in `LEFT_OUT` appears
      in step 1 with `--write`, and a `LEFT_OUT` entry the template no
      longer has fails the check (tests over a fixture).
- [ ] `01-new.patch` only adds `ANCHOR` and `ANCHOR_END` lines (a test),
      and step 1's page still shows every snippet.
- [ ] The nine patches of steps 02–10 apply in turn to a fresh game made
      with step 1's command, apart from `LEFT_OUT` and the engine's path,
      and the game compiles after each.
- [ ] Step 1's file table and its words on what `shuyi new` asks match
      the template and the quick start.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, over a fixture template: `LEFT_OUT` both ways, the engine's path
  made relative, the anchor patch's rule, and `--record 01`.
- Each step's own tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
