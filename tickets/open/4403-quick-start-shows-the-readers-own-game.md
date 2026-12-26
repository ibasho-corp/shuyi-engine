---
id: "4403"
title: "The quick start and step 1 show what the reader's own game does: the true answer, a first change seen as it is saved, and commands that run in PowerShell"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4403 — The quick start shows what the reader's own game does

## Context

From the audit of 2026-12-22, read in the pages and the template. Nothing
was run. The book teaches on *Moon Garden*, a finished small game whose
code is `site/snippets/`. A reader makes a folder of that name with `shuyi
new moon-garden --template blank` and gets one title screen. The page says
"`blank` is one screen, a title" (`quick-start.md:160`). It never says that
the garden of the later chapters isn't in that folder. So:

- **The answer shown isn't theirs.** `quick-start.md:209-222` says "For
  Moon Garden … the answer looks like this", with `Enter plant · Backspace
  leave` and no box. The template's help line is `{Cancel} leave`
  (`templates/shuyi-default/base/crates/game/files/en.ron:15`), and its
  title draws a double box (`title.rs:94`).
- **The picture isn't theirs.** `testing.md:88-94` gives `frame-png
  garden.png --keys "Enter Right Enter"` and says "That command makes
  this", over a picture of the garden. In the reader's folder it draws the
  title.
- **Six of the chapters' eight edits have no file to change.** The
  `book-*` tries of `site/tutorial/tries.toml` with edits change
  `src/screens.rs`, `src/frame.rs`, `src/rules.rs`, `files/garden.ron`
  (two) and a palette colour `sprout`. A blank game has none of them. For
  the Rust ones `try_it.md:54` says "try it on your own machine, where
  `cargo run` builds the game again". No page names the crate, and it has
  no program that opens a window.
- **The first change is taught the slow way.** `quick-start.md:253` and
  `box-pusher/01-new.md:137` say to edit `en.ron` and run again: close the
  window, build (the files are embedded), start. The engine reloads a new
  game's text, colours and keys as they are saved (`BasicReload`,
  `crates/ui/src/basic.rs`). Only chapter 3 says so
  (`assets-and-formats.md:433`, `cargo shuyi run --watch`).
- **Three commands fail in PowerShell**, the shell the quick start gives
  Windows readers. `NAME=value command` is a bash form: `testing.md:140`
  (`SHUYI_CAPTURE`), `testing.md:404` (`SHUYI_BLESS`) and
  `crates/cli/errors/SH1005.md:14` (`SHUYI_LINK`). The skills have it too:
  `shuyi-perf/SKILL.md:91` and `:118`, `shuyi-test/SKILL.md:234`. Step 9
  shows both forms (`09-test.md:188-196`).

2819 (done) moved the chapters to Moon Garden, and nothing compared the
pages with the game the reader makes.

## Nick input

None.

## Scope

**In:**
- **The quick start** says in one sentence that `shuyi new` makes the title
  screen alone, and that the garden the chapters show is a finished game in
  the engine's repository, with a link to `site/snippets`.
- **The printed answer** is the one a new game gives, copied from a run.
- **The first change comes right after the first `cargo run`:** `cargo shuyi
  run --watch`, edit `crates/game/files/en.ron`, save, and the title in the
  open window changes. The path is said before the diff, not after it. The
  headless run, the picture and the gates follow. Step 1's word and colour
  changes use `--watch` too, and it says once that a change to Rust still
  needs `cargo run`.
  - Say that the first `cargo shuyi` builds the game's tool program, and
    that `--watch` needs a window, so not in the Codespace.
- **`testing.md`** says its picture is Moon Garden's.
- **Moon Garden runs from a checkout:** `site/snippets/src/bin/moon-garden.rs`
  calls `quick_start::main()`. A Rust try of `step = "book"` says whose code
  it changes and the command, `cargo run -p book-snippets --bin
  moon-garden`, in `try_it.md` and in its twin (`TRY_RUST`,
  `crates/xtask/src/llms.rs:1309`).
- **The six commands** get their PowerShell form beside the bash one, as
  step 9 has it.
- **Two guards**, below.

**Out (do not do):**
- Playing Moon Garden on the site, and a playground for it (4404 does it).
- Making step 1's code from the template (2850 does it).
- `check_text` in a blank game (4085 does it), and the sentence on a second
  language (4163 does it).

**Either order with 4266** (a new game's window is behind a feature, and
`cargo play` opens it): if 4266 is done, the pages say `cargo play` where
this ticket says `cargo run` of a new game; if not, nothing to do (4266
changes them).

**Either order with 4083:** if 4083 is done, a new game's title is the
engine's menu, and the printed answer and the first change are taken from
it; if not, 4083 changes both when it changes the title, and the guard
fails until it does.

## Implementation steps

1. Make a blank game named Moon Garden and run the page's commands in its
   order. Keep the answers. Try `--watch` with the `en.ron` edit.
2. The pages. `quick-start.md` is capped at 1,860 words and `01-new.md` at
   2,500 (`tools/book-budget.ron`): cut the false block's words to make
   room, and raise no cap.
3. The binary, `try_it.md`, `TRY_RUST` and its test.
4. The PowerShell forms.
5. The guards.

## Acceptance criteria

- [ ] **Guard:** CI's `templates` job (its `blank` leg) sets the made game's
      `title.name` to Moon Garden, runs `cargo shuyi run --frames 30`, and
      compares the answer, its empty rows left out, with the block on
      `quick-start.md`. It fails on today's page.
- [ ] **Guard:** `check-book` fails a fenced shell block with a line
      `NAME=value command` when the same page has no `$env:NAME`. It reads
      the book, `crates/cli/errors/` and `skills/` (a fixture of each
      case).
- [ ] On the quick start, the first change stands before the headless run,
      and both it and step 1 name `run --watch`.
- [ ] `cargo run -p book-snippets --bin moon-garden` opens the garden (tried
      once, in the notes).
- [ ] `check-book` passes with no cap raised.
- [ ] The book's chapter is updated (2802): this ticket is that change.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the shell-block check, and `try_it`'s twin for a Rust try of
  `book` and of a step.
- Integration: the `templates` job's comparison.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
