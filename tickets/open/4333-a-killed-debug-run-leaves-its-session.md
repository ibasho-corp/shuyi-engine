---
id: "4333"
title: "A debug build's session is on the disk as it is played, so a killed, hung or crashed run leaves a record that plays"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/sessions.rs", "crates/app/src/sessions/**", "crates/platform/src/session.rs", "crates/platform/src/dropped.rs"]
---

# 4333 — A killed debug run leaves its session

## Context

Found by the audit of 2026-12-22 (three auditors), by reading the code.

A debug build records every run (ADR-0072, ADR-0074), and an agent plays
the record headless to see what happened. But the record is a `Vec` in
memory (`Recorder::record`, `crates/platform/src/session.rs:402`), and it
reaches the disk in two cases only: the debug menu asks
(`crates/app/src/lib.rs:687`), or the loop ends with `Quit` (line 713).
Every other end of a run loses it:

- the process is killed: an agent stops its background `cargo run`, a
  terminal closes, a hung game is ended by hand;
- a stack overflow, an abort, a driver's fault, a power cut;
- a caught panic, which 3060 covers.

Those are the runs a developer most wants to replay. The
`shuyi-debug-replay` skill sends an agent to `sessions/`, which is empty
after it stopped the game itself.

**What a frame costs.** ADR-0072 puts an hour of idle frames with music
under 16 MB of text: 16 MB / 216,000 frames is about 75 bytes a frame, or
4.5 KB a second at 60 frames a second. `docs/research/2905-code-reload.md`
measured 513,656 bytes for ten minutes (37,826 frames), about 0.9 KB a
second.

**A dropped file would stall it.** `DroppedFile`
(`crates/platform/src/dropped.rs:32`) derives `Serialize` over a
`Vec<u8>`, so RON writes a list of decimal numbers: by count about 4.6
bytes for each random byte (2.57 digits, a comma and a space), so a 28 MB
file makes a line of about 128 MB. Base64 takes 1.33.

## Nick input

None. Only builds with debug tools record, as today.

## Scope

**In:**
- **A part file, desktop only.** While it records, `sessions/disk.rs`
  writes `<start>.session.part` beside the kept sessions:
  - its first line is a marker comment with a version;
  - then the head: the record with no frames, on one line, once the load
    has been handed the store (`Recorder::handed_over`). Frames before
    that are held back and follow it;
  - then one line for each finished frame, written as the frame ends, with
    no buffer kept in the process, so the process may die at any point. No
    flush to the disk: a power cut may lose the last seconds;
  - `reloaded_at` and `truncated` change later, so each is a line of its
    own when it happens.
- **Only frames that can't change any more.** `Recorder::begin` takes the
  last frame back while a load waits (`fold`). `App` says how many frames
  are settled (`App::session_settled() -> usize`).
- **The record stays in memory.** `App::session` and `take_session` keep
  their meaning: the debug menu, the live link and the harness read them.
- **At a quit** the whole record is written as today, then the part file
  is removed.
- **`SessionRecord::from_ron` reads a part file too**, told by its marker:
  a last line cut short is dropped, and `limits()` says "the game stopped
  without quitting after frame N". So `shuyi run --session`,
  `scene --session` and MCP's `start` take one with no change.
- **Its own ring:** the newest five part files stay, apart from the ten
  whole sessions, so killed runs never push those out. They are pruned at
  start. A running copy holds a lock on its part file, and one that is
  locked is never removed.
- **A write that fails** logs one warning, ends the part file, and the
  record goes on in memory.
- **`DroppedFile`'s bytes are base64** in a record, and the old list of
  numbers still reads. `crates/platform/src/link/base64.rs` moves out of
  the `link` module, with a re-export at its old path, which `shuyi-cli`
  uses. `FORMAT_VERSION` stays 1: the field means the same.
- An ADR that amends ADR-0074 §2, the `shuyi-debug-replay` skill,
  `docs/platform-backends.md` and the book's testing chapter.
- **Either order with 4529** (`shuyi crash` lists a game's sessions): if
  4529 is done, add the part file's name to those it lists; if not,
  nothing to do (4529 lists it).
- **Either order with 3060:** if 3060 is done, remove its `cut_at_panic`
  and `write_at_panic`: the report names the part file, which already ends
  before the frame that panicked; if not, nothing to do (3060 names the
  part file and writes no record of its own).

**Out (do not do):**
- The web: it has no files.
- Taking the frames out of memory, and raising `MAX_SESSION_FRAMES`: going
  back in a running game (2357) and the hand-over to a rebuilt game (3724)
  read the record in memory. A follow-up if memory is shown to matter.
- Recording in shipped builds (parked 3047's question).
- Turning part files into whole sessions at the next start.

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

**Split:** past 1,000 lines, split off the base64 form of dropped files
(step 6) into a new ticket.

## Implementation steps

1. **Measure first**, with a throwaway loop: one unbuffered 80-byte write
   a frame for 10,000 frames on Windows. Go on as planned if the 99th
   percentile is under 0.2 ms. If not, keep a buffer of at most a second
   and write it out in the panic hook, and say in the docs what a kill
   loses.
2. The part's text in `session.rs`: a writer for the head, for a frame
   and for the late lines, and the reader. Property: writing any record
   as a part and reading it gives the record.
3. `App::session_settled`.
4. The file, its lock and its ring in `sessions/disk.rs`; `Kept` writes
   after each frame in `run`'s loop, and removes the part at a quit.
5. The test that kills a child process (below).
6. Base64 for `DroppedFile`.
7. The ADR, the docs and the skill.

## Acceptance criteria

- [ ] **A kill:** a test starts a child process that records the toy
      through the same writer, kills it after it says frame 300, and plays
      the part it left: at least 295 frames, no `first_difference`, and
      the limit says the game stopped without quitting.
- [ ] A part cut at every byte of its last two lines reads, or says why it
      can't when the head itself is cut; it never panics.
- [ ] A load that waits for the platform (the last frame taken back)
      writes no frame twice.
- [ ] A clean quit leaves the `.session.ron` it leaves today, byte for
      byte, and no part file.
- [ ] Six killed runs leave five part files and every whole session; a
      locked part file stays.
- [ ] A storage folder that can't be written logs one warning, and the
      game plays on.
- [ ] A record with a 1 MB dropped file is under 1.4 MB of text, and a
      record with the old list of numbers still reads.
- [ ] Step 1's numbers are in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: a record written as a part and read back is equal; any cut
  reads as a prefix of its frames.
- Unit: the ring of part files, the late lines, both forms of dropped
  bytes.
- Integration: the killed child process, on Windows and Linux in CI.

## Completion notes

*(Filled in by the session that completes the ticket.)*
