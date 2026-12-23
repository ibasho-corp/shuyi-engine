---
id: "3877"
title: "One file over 16 MiB, or one that can't be read, no longer turns off hot reload for the whole game"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/folder.rs", "crates/app/src/lib.rs", "crates/app/src/watch.rs"]
---

# 3877 — One big file doesn't stop `--watch`

## Context

Found by the audit of 2026-12-22, by reading.

`cargo shuyi run --watch` prints that it watches the game's folder
(`crates/cli/src/watch.rs:102-105`), and the game reads the folder with
`watched_folder` (`crates/app/src/folder.rs:215`). Its limit for a file is
`DEFAULT_MAX_BYTES`, 16 MiB (`:223`). The engine's own formats take more:
sounds and pictures up to 64 MiB (`MAX_SOUND_BYTES`,
`crates/assets/src/audio/formats.rs:23`; `MAX_PNG_BYTES`).

`read` returns an error at the **first** file over the limit (`:164`), and
`watched_folder` then logs one warning and returns `None`. So:

- a 20 MB source picture, or a long sound effect saved as a WAV, anywhere in
  `files/`, and the game runs on its embedded files. No later edit of any
  text, palette or picture shows. The command has already said that it is
  watching;
- a file whose name isn't UTF-8, or one an editor holds at that moment, does
  the same.

The poller does the right thing for the same file: it says so once and goes
on with the others (`watch.rs:62`). So a big file added **while** the game
runs is passed over, and the same file there at the start disables
everything.

`preview_folder` (`crates/app/src/lib.rs:1039`) has the same limit and the
same rule: one big file in a writer's folder replaces the whole dialogue
preview with an error.

`tickets/done` has no earlier fix of this.

## Nick input

None.

## Scope

**In:**
- **The limit**: one constant beside `DEFAULT_MAX_BYTES`, the largest a
  format of the engine takes, used by both callers. A test holds that it is
  at least `max_bytes` of every built-in format, over the list
  `crates/assets/src/format/builtin_tests.rs` already has.
- **A tolerant read for these two**: a file over the limit, unreadable, or
  whose name isn't UTF-8 is left out, with one warning that names it and why,
  and the rest is read. A path the layer refuses is left out the same way.
  The folder itself not being readable stays an error.
- **What is left out is tried again as the poller would**: a file over the
  limit when it changes; one that couldn't be read at the next look. So the
  first kind goes in what the poller has `seen` and the second doesn't.
- The embedded copy still answers for a file left out.
- `read_folder`, `read_folder_keeping` and `read_watched_folder` stay as
  strict as they are: they are for mods and a game's own folders, and their
  docs promise it.
- `docs/formats.md`, *Hot reload*: the limit, and what a file over it does.
- **Either order with 2270:** if 2270 is done, its `disk-files` build reads
  `files/` with this tolerant read, as there a strict one would stop the game
  from starting; if not, nothing to do (2270 uses it when it lands).

**Out (do not do):**
- A note over the frame about a file left out.
- The bounds of a mod's folder (2147).
- Reading a big file in parts.

## Implementation steps

1. Write the first test below and see it fail.
2. Give the private `read` a way to say what to do with a file it can't take
   (stop, or leave out and note), and pass "leave out" from `watched_folder`
   and `preview_folder`. For the preview that is a `pub(crate)` function
   beside `read_watched_folder`.
3. Return the files left out, so the test reads them and the callers log
   them.
4. The constant and its test, then the docs.

## Acceptance criteria

- [ ] A folder of one good file and one over the limit: the good file is in
      the layer, a change to it reloads, and one warning names the other with
      its size limit. **Guard:** this test, over both callers' path.
- [ ] A file left out as too big and then saved smaller is in the layer at the
      next look.
- [ ] A file that couldn't be read at the start is in the layer at the next
      look, without a change to it.
- [ ] A 20 MiB file is read by both callers.
- [ ] A built-in format with a larger `max_bytes` than the constant fails a
      test.
- [ ] `read_folder` on the same folder still gives `TooBig` (today's test
      passes unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`folder.rs`, `watch.rs`): the cases above, in a temporary folder with
  a small limit passed in, so no test writes 64 MiB; a name that isn't UTF-8
  on Unix only.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
