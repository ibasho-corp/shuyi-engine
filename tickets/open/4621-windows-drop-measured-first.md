---
id: "4621"
title: "A drop over the limits on the Windows window is refused before its files are read, and each refusal is logged with its reason"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/drops.rs", "crates/app/src/drops/windows.rs", "crates/platform/src/dropped.rs", "docs/platform-backends.md"]
---

# 4621 — A drop over the limits on Windows is refused before it is read

## Context

Found by the audit of 2026-12-22, by four auditors on their own, by
reading the code. Not run.

A game takes at most 16 dropped files of at most 256 MB each. The check,
`dropped::accept` (`crates/platform/src/dropped.rs:111`), runs in `App` on
files whose bytes are already in memory.

On Windows the engine reads the drop itself. The window's procedure
answers `WM_DROPFILES` with `drops::read`
(`crates/app/src/drops/windows.rs:163`), which calls `std::fs::read` on
every file (`crates/app/src/drops.rs:47`), on the game's thread. It does so
whether or not the game wants files. So:

- a player who drops 2,000 photos of 5 MB by mistake waits while 10 GB are
  read, and then the drop is refused for its count;
- a video of a few GB is read whole and then refused for its size;
- a file that can't be read, or that memory has no room for, is left out
  by `.ok()?` with no line in the log.

**How it came about.** ADR-0103 (3092, done) accepted that "the size limit
bounds what the game is handed, not what the backend reads", because
miniquad reads the file before the engine sees it. ADR-0104 (3307, done)
then made the engine read drops itself on Windows, and kept the reading as
it was. The reason no longer holds there. On Linux, macOS and the web
miniquad still reads first, so this ticket is about Windows alone.

`folder::read_file(path, limit)` (`crates/app/src/folder.rs:243`), in the
same crate, already checks a file's length first and never reads more than
a byte past the limit.

## Nick input

None.

## Scope

**In:**
- `drops::read` keeps the paths that are files, as today, and then counts
  them. Over `MAX_DROPPED_FILES` it reads none. A dropped folder doesn't
  count toward the 16, as it doesn't today.
- Each file is read with `folder::read_file(path, MAX_DROPPED_BYTES)`. One
  that is too big or can't be read is left out, and the others still come.
- The two refusal texts become functions in `shuyi_platform::dropped`, over
  a count and over a name and a size. `accept` and the backend both use
  them, so the words are the same. They name the file, never its folder:
  don't log `FolderError`, which prints the whole path.
- The backend logs each refusal, and each file that can't be read, as a
  warning of the target `platform`: a drop left with no file gives no
  event, so `App` can't log it.
- `App` keeps calling `accept`: it is the check for the other backends and
  the Harness, and for two drops joined in one frame.
- ADR-0103's consequence and ADR-0104's line on the message loop get a
  short amending ADR (the `write-adr` skill), and
  `docs/platform-backends.md`'s row for `FilesDropped` a sentence.

**Out (do not do):**
- A limit on a drop's total. 16 files of 256 MB still read 4 GB on the
  game's thread. Say so in the ADR.
- Reading on another thread.
- Linux, macOS and the web, where miniquad reads. Drops over winit (3327,
  parked): keep the function free of Windows types so it can use it.

## Implementation steps

1. Give `read` its two limits as arguments, so that a test uses small
   ones, and have it answer the files and the refusals.
2. Move the texts, and log the refusals in `procedure`.
3. The ADR and the docs.

## Acceptance criteria

- [ ] **Guard:** 17 files, with a reader that counts: no byte is read, and
      the reason is the text `accept` gives.
- [ ] A file one byte over a small limit is refused with its name and
      size, unread; a file beside it still arrives.
- [ ] 16 files and 2 folders in one drop: the 16 files arrive.
- [ ] A sparse file of 300 MB (`File::set_len`) is refused with the real
      limit.
- [ ] A file that can't be opened gives a warning that names it without
      its folder.
- [ ] `a_dropped_folder_is_left_out_and_the_files_with_it_still_come` and
      the tests of `accept` pass unchanged.
- [ ] By hand on Windows: a drop of a file over 256 MB on Hello, Grid
      doesn't stop the frames, and the log says why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases above, in `drops.rs`, whose tests run on every system.

## Completion notes

*(Filled in by the session that completes the ticket.)*
