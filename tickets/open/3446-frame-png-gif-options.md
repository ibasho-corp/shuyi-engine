---
id: "3446"
title: "shuyi clip for a store or README picture: a crop, several time spans in one GIF, a held last frame"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4016"]
nick_input: none
completed:
---

# 3446 — `shuyi clip` for a store or README picture

## Context

- **The game ticket:** game#1403
  (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1403-the-readme-gif-from-frame-png-alone.md`),
  from the game's third engine-friction sweep, game#1397 (row C7). It is
  not a blocker. It names `frame-png`; the command is `clip` now.
- **The job:** make an animated picture of a game's own moments for a
  README or a store page in one command, small enough to put on the
  page.
- **The friction numbers:** sweep game#1397.
  - What the game would keep: about 40 lines, its table of clips.
  - What it had then: about 350 production lines of
    `crates/tools/src/readme_pictures.rs` (game ticket 1264).
  - Ratio: about 9×. Outcome 1, an engine feature.
- **What the engine has:** `shuyi clip` (`crates/cli/src/contract/clip.rs`,
  3713, done) makes a looping GIF of one span of a replay: `from`, `to`,
  `stride`, `scale`, up to 600 frames (`MAX_CLIP_FRAMES`), with the
  memory bounded (`MAX_HELD_BYTES`) and the file's size too
  (`max_bytes`). 4016 makes it store each frame's changed rectangle, and
  one longer frame for a picture that repeats, which is what makes the
  file small.
- **What is missing in `clip`:**
  - it can't leave out rows (a help bar, say);
  - it can't skip from one stretch of time to another;
  - it doesn't hold the last frame before the loop.
- **An example from a game that isn't tactics:** a platformer's store
  GIF showing the first jump and the boss intro, without the debug
  overlay's row.

Amended 2026-12-22 (audit): the work moved from `frame-png --gif` to `clip`, which has since gained the frame limit and one span; 4016 writes the only delta encoder.

**From 4016 (done):** the encoder is `codec::encode_delta_gif`: it writes
each changed rectangle with how many frames' time it stays, and carries a
delay past 65,535 hundredths on with 1x1 frames (`parts`). `hold_ms` adds
to the last change's time there, and `crop` cuts the painted frames before
it sees them.

## Nick input

None.

## Scope

**In:**
- **`spans`** on `ClipInput`: a list of `{from, to}`, in frames as `from`
  and `to` count them, in order. Refused with `from` or `to`, when one
  ends before it starts, and when two overlap or are out of order; the
  error names the span. `Pick` counts its stride from each span's own
  first frame. `max_frames` caps all the spans together.
- **`crop`**: a rectangle `x,y,w,h` in console pixels, clipped to the
  frame (an empty result is an error), cut from each painted frame.
- **`hold_ms`**: how long the last frame shows before the loop, 0 to
  60,000, rounded to the GIF's hundredths of a second. Without it the
  last frame shows as long as today.
- The CLI flags `--span <from>..<to>` (repeatable), `--crop x,y,w,h` and
  `--hold <seconds>`, for `clip` and `compare`.
- **`compare`** nests `ClipInput`, so it takes them too: the same spans
  in both runs, the crop on each half before they are joined, and the
  hold on the joined last frame.
- **The API is additive.** Without the new fields `clip` and `compare`
  write the same bytes as before.
- The schemas, the help text and `docs/contract.md`.

- **Either order with 3468:** if 3468 is done, `crop` is its
  `frame_png::Crop`; if not, add `Crop` here in
  `crates/cli/src/frame_png.rs` (`parse` for `x,y,w,h`, `apply` on an
  `Image`) and 3468 uses it.

**Out (do not do):**
- Any new flag or field on `frame-png --gif` or the `frame_png`
  operation. Its default bytes and its 64 frames stay.
- The encoder: 4016 writes it.
- Lossy palettes or dithering, WebP or video output.

**Estimated size:** about 400 lines (code 160, tests 180, docs 60),
estimated from the steps.

## Implementation steps

1. Read the game's `crates/tools/src/readme_pictures.rs` (public
   repository) if it is still there: `Joiner`, `join` and `paint` are the
   reference for what the four clips need.
2. `ClipInput`'s three fields and `check`, then `Pick` over several
   spans.
3. The crop in `paint`, after `Session::play_painting` answers. Read how
   `Session::picture` picks the scale when the input gives none, and
   scale the rectangle by it. The memory cap still counts whole frames,
   since they are held whole while the run plays.
4. The last frame's delay in the encoder as 4016 left it.
5. The flags in `clip_arg`, the schemas, the book's *Tools for agents*,
   and the `shuyi-ship` skill (store pictures).

## Acceptance criteria

- [ ] Two spans of 10 and 5 frames give `Gif::frames` 15 long, and a
      third that overlaps is refused, naming it.
- [ ] With a stride of 4, each span's first frame is painted.
- [ ] `--crop` leaves the given rows out of every frame, and the GIF's
      size is the crop's times the scale.
- [ ] `--hold 3` makes the last frame's delay 3 s.
- [ ] `compare` with a crop and two spans keeps both halves the same
      size and length.
- [ ] `clip` and `compare` without the new fields, and `frame-png --gif`,
      write the same bytes as before (golden).
- [ ] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated, or the completion notes
      have a `Skills:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `ClipInput::check` on spans, `Pick` over spans with a stride and
  a cap, and the flags' parsing.
- Integration: `clip` on the toy game with spans, a crop and a hold.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
