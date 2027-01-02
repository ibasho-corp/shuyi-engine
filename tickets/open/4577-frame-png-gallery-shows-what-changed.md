---
id: "4577"
title: "frame-png --gallery draws a game's named states in one run and answers one picture of only those that changed"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4577 — frame-png --gallery shows what changed

## Context

Found by the audit of 2026-12-22 in the transcripts of a real game made
with the engine (Wurmvor Idle, 2026-12-19 to 23): 313 sub-agent
transcripts, counted with a text search.

- They hold 2,187 logged reads of a PNG. The log repeats parallel calls,
  so perhaps 1,500 are real (an estimate from one transcript counted by
  hand).
- 94 logged calls run the game's own `scripts/gallery.sh`: 58 named states
  of its screens, and a loop that starts the tool program once for each.
  One run made 14 pictures in 27.7 s. The agent then opened each picture
  in a call of its own, changed something, and did it all again.

How many of those reads were of pictures that hadn't changed was not
counted.

The engine has something close, which the game could not use.
`frame-png --shots` draws the `shots` part of `shuyi.ron` in one process,
but those are the book's kept pictures (`crates/cli/src/frame_png/kept.rs`):

- it takes no other argument (`crates/cli/src/lib.rs:1087-1097`), so no
  subset;
- it always writes `shots/<name>.png` in the project's root, and fails
  over any file there that no shot names. This game's bought art must
  never reach its public repository, so its pictures can't go there;
- it prints one line for each picture and never says which are new or
  different.

4003 (`shuyi tour`) puts each screen and each scenario's last frame on one
sheet. It doesn't know states a game names, such as a full bank with a
tool in hand, nor what changed since the last look.

## Nick input

None.

## Scope

**In:**
- **A `gallery` part in `shuyi.ron`**, beside `shots` and of the same
  type: names to `frame-png` arguments. States to look at while working,
  never kept or checked.
- **`frame-png --gallery [--only <names>] [--out <dir>]`:**
  - draws each entry in the game's tool program, one process for all;
  - `--only a,b,shop-*`: names, or a start and `*`. A name that matches
    nothing is an error with the names there are;
  - `--out`: where `<name>.png` goes, `target/shuyi/gallery` unless said,
    which git ignores;
  - an entry whose arguments fail is reported with its name, and the
    others are still drawn. The exit code is then 1.
- **What changed.** Before it writes `<name>.png`, it compares the new
  pixels with the file there (`first_difference`). It prints the names in
  three groups, `changed`, `new` and `same (N)`. The files are the memory:
  a run with nothing changed says so in one line. To compare with another
  commit, draw both into one `--out` folder.
- **One sheet of what changed**, `<out>/changed.png`, of the changed and
  the new, when there is more than one. Its tiles are numbered, as the
  sheet's font has digits alone, and the printed list gives each number
  its name. Past 12 tiles it goes on in `changed-2.png`. With nothing
  changed, an older `changed.png` is deleted.
- `docs/contract.md` or where `frame-png` is documented, the book's
  *Testing* chapter beside `--shots`, and the `shuyi-screen` and
  `shuyi-test` skills: how an agent looks at a screen it changed.

**Out (do not do):**
- Playing a shared start of two entries once. It isn't measured, and it
  risks another picture than a fresh start gives.
- Decoding images once for all entries: 4017's cache can do it.
- A gate that fails when an entry changes: `shots` and `check_shots` do
  that.
- An MCP tool: a session has `frame_png` for the state it is in.
- Adding entries to the template. A new game has nothing to show yet.

## Implementation steps

1. **Time it first.** On a game with a real list, or Hello, Grid with 14
   entries: 14 runs of `frame-png` against one `--shots` of the same 14.
   Write both in the notes. If one process saves nothing, the ticket still
   stands on the changed list: say so.
2. `project.rs`: the `gallery` part, its names checked as `shots`' are.
3. `frame_png/gallery.rs`: the options of an entry (share
   `kept::shot_options`, whose folder and part name become arguments), the
   choice by `--only`, the compare and the write.
4. `sheet.rs`: split `build` into the layout with a label for each tile,
   and the caller that makes the times.
5. The argument reading in `lib.rs`, the usage text, the docs, the skills.

## Acceptance criteria

- [ ] On Hello, Grid with a `gallery` of three entries: the first run says
      `new` for each. A second says `same (3)` in one line and leaves no
      `changed.png`. After one file of the game changes what one entry
      shows, a third says `changed` for that one alone.
- [ ] With two changed, `changed.png` holds two numbered tiles, in the
      order the list prints.
- [ ] `--only` draws only what it names, and the files of the others stay
      as they were.
- [ ] An entry with a wrong argument is named, and the others are written.
- [ ] Nothing is written outside `--out`, and `shots/` and `--shots` work
      as before.
- [ ] A picture written again with another PNG compression is `same`.
- [ ] The notes have the times of step 1.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `--only`'s matching; the three groups; the sheet's numbers and
  its pages; the part's parsing and its bad names.
- Integration: the three runs on Hello, Grid, in a temporary folder.

## Completion notes

*(Filled in by the session that completes the ticket.)*
