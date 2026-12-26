---
id: "4804"
title: "A player whose copy of a game is incomplete reads what to do, whole, in the window and in the package's note"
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

# 4804 — An incomplete copy says what to do

## Context

Found by the audit of 2026-12-22, by reading the code.

A release ships its files as `<name>.pack` beside the program. A player
can end up without it: they started the program from inside the `.zip`,
dragged the program alone to the desktop, or replaced the program and not
the pack. Three things then go wrong.

**1. The words are for the developer.** The window shows
(`crates/app/src/pack_file.rs:141-155`, `crates/assets/src/pack.rs:363-390`):

```text
files: the game's files, my-game.pack, aren't beside the program (looked in
C:\Users\…): bake it again with the game's export, and keep it beside the
program
```

or "the pack was baked for "x 1.0" and this game is "x 1.1": bake it
again with `shuyi bake`". A player can do neither.

**2. The end is cut off.** `draw_errors` (`crates/app/src/backend.rs:415`)
wraps at a fixed 150 characters (`ERROR_WIDTH`, `lib.rs:1114`) at size 22.
A new game's window is 784 wide, which holds about 80 of them (an
estimate), and half as many at a display scale of 200 %. So the
instruction runs off the right edge. This is so for every load error.
`draw_reload_errors`, the next function, already measures the window.

**3. The package's note doesn't say it.** `HOW-TO-OPEN.txt`
(`crates/cli/src/export/desktop.rs:62-80`) tells Windows players about
SmartScreen, not that the `.zip` must be extracted first. It gives macOS
players the steps for macOS 15 and later alone, while the package runs
from 14.2 (`MACOS_FLOOR`). The Linux package has no note, though since
ADR-0193 what a player starts is a shell script beside `<bin>.bin`, which
a file manager may open as text.

## Nick input

None.

## Scope

**In:**
- **The player's sentence first**, in a desktop build without debug tools.
  `PackFileError` gets one pure function that takes whether the build has
  debug tools and whether it is the web, and `Display` calls it:
  - missing: "This copy of the game is incomplete: <file> isn't beside the
    program. If you opened the game from inside the .zip, extract the whole
    .zip into a folder and start it from there.";
  - refused: "The game's files are damaged or from another version.
    Download the game again and extract all of it.";
  - unreadable: what the system said, then the sentence for refused.
  - Then one line, "For the developer:", with today's text, "bake it
    again" included. A build with debug tools, and the web, keep today's
    text alone.
- **No `files:` before it.** `BasicGame::ctx`
  (`crates/platform/src/basic.rs:381`) answers the reason alone when the
  files are unreadable. `data()` keeps its `ContentError`.
- **One wrap, measured.** `draw_errors` and `draw_reload_errors` share one
  function for how many characters fit the window; `ERROR_WIDTH` goes.
  `wrap` also breaks a word longer than the line (a path), which it leaves
  whole today.
- **The notes** (`desktop.rs`):
  - `WINDOWS_NOTE` opens with: extract the whole `.zip` into a folder
    first, and keep its files together;
  - `MACOS_NOTE` adds macOS 14: Control-click the app, choose Open, then
    Open again;
  - a new Linux note, naming the program: extract the archive, then run
    `./<bin>` in a terminal, or the file manager's *Run as a Program*. It
    says nothing of the menu: that needs two steps
    (`docs/targets/desktop.md:84-86`).
- What lists the note's systems: `shipped`, `tools/export-check/linux.txt`,
  the test that asserts Linux has none (`export/disclosure/tests.rs:598`),
  ADR-0058's list (an amendment), `docs/targets/desktop.md`,
  `docs/contract.md`, the book's *Targets and export*, the `shuyi-ship`
  skill, and the doc comments of `shipped` and `pack`.
- `Behaviour:` lines: the error's text, and the Linux package's new file.

**Out (do not do):**
- The same messages on the web: the page has its own (3052).
- Signing (3051), an AppImage (3339).
- Embedding the pack in the program.
- A game with its own loader that shows `PackFileError` itself: it gets
  the new `Display`. The worker searches the game for `bake it again` and
  says in the notes what it found.

## Implementation steps

1. `pack_file.rs`: the pure function and its tests, one for each variant,
   with and without debug tools. Tests run in a build with debug tools, so
   the answer for players is tested through the function.
2. Keep the phrase "bake it again" in the developer's line:
   `examples/hello-grid/tests/it/pack.rs:75`, `pack_file.rs:534` and
   `:554`, and `ci.yml:717` look for it.
3. `BasicGame::ctx`.
4. The wrap: `chars_that_fit(window_width, glyph_width) -> usize`, pure,
   used by both; the long word in `wrap`, whose test
   `long_lines_are_broken_at_spaces` changes in one case.
5. The notes and every place in the list above.
6. By hand: export Hello, Grid for the session's system, delete the pack,
   start it, and put the picture in the PR.

## Acceptance criteria

- [ ] **Guard:** for each variant, a desktop build without debug tools
      gives a first line that names no tool (`bake`, `shuyi`, `export`),
      and its last line holds today's text.
- [ ] With debug tools, and on the web, the text is as today.
- [ ] **Guard:** no wrapped line is longer than what fits a window of 784
      and of 392 logical pixels, for a text with a 200-character path in
      it.
- [ ] A Linux export holds `HOW-TO-OPEN.txt`, and the exposure report
      lists it as written by the export.
- [ ] The Windows note's first instruction is to extract the `.zip`, and
      the macOS note has steps for 14 and for 15.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the texts, the wrap, the width.
- Integration: Hello, Grid with a missing pack and with one of another
  stamp (`examples/hello-grid/tests/it/pack.rs`); the export's file lists.

## Completion notes

*(Filled in by the session that completes the ticket.)*
