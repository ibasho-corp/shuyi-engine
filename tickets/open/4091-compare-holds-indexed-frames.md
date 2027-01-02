---
id: "4091"
title: "clip and compare hold their frames as palette indexes while they play, so 120 frames at 1280x720 fit"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4091 — clip and compare hold their frames as palette indexes while they play

## Context

From 4016 (done). `clip` and `compare` hold every painted frame as RGBA8,
4 bytes a pixel, under `MAX_HELD_BYTES` (512 MiB,
`crates/cli/src/contract/clip.rs`). `compare` holds two copies, so 72 of
its 120 default frames fit at 1280x720 (arithmetic: 512 MiB / 2 /
3,686,400 bytes). A whole frame as palette indexes is 1 byte a pixel, a
quarter, so 120 frames fit with room to spare.

Measured by 4016 on Hello, Grid's stage at 768x768, 60 frames of which 30
differ from the one before, `shuyi-cli` built optimized as in a game, a
busy PC (read these as ratios), median of 5: the encoder went from 1,375 ms
and 500,641 bytes (whole frames, before 4016) to 36 ms and 26,120 bytes
(`codec::encode_delta_gif`). Holding the frames is now the limit, not
encoding them.

**Either order with 4522:** if 4522 is done, `clip` writes an APNG when a
GIF can't hold a frame's colours, so a run that can't be indexed falls back
to RGBA frames and today's cap; if not, nothing to do here (4522 does it).

## Nick input

None.

## Scope

**In:**
- A new method on `Session` that plays as `play_painting` does and hands
  each picture to a callback as it is painted, so a clip indexes it and
  drops the RGBA. It has a default that calls `play_painting`.
  `Session::play_painting`, a public trait method, stays.
- `clip` and `compare` hold each frame as its palette and one byte a pixel,
  and `frames_held` counts that.
- Past 256 colours in all, each frame keeps its own palette (at most 256
  colours, 768 bytes), and the GIF has a palette per frame, as today. A
  frame of more than 256 colours is refused as today, naming the frame,
  as soon as it is painted.
- `compare` joins the two palettes of each pair: the joined picture is the
  frame whose colours are counted, as today, and more than 256 of them is
  the same refusal.
- The bytes of a clip that fit under the cap before don't change.
- A `Behaviour:` line: more frames are painted before a clip is cut.

**Out (do not do):**
- Quantizing or dithering colours.
- `frame-png`.
- The encoder itself (4016 wrote it): it takes indexed frames, not a new
  format.

## Implementation steps

1. `crates/cli/src/contract/session.rs`: the method, with its default.
2. `codec.rs`: an indexed frame (palette and indexes) from an `Image`, and
   `encode_delta_gif`'s body over indexed frames, its public function
   building them from `Image`s.
3. `clip.rs`: `paint` indexes as it goes; `compared` joins indexed pairs.

## Acceptance criteria

- [ ] `compare` of 120 frames at 1280x720 isn't cut (a test of the numbers
      `frames_held` is asked).
- [ ] The existing `clip_digest` snapshot and the delta round trips of
      `codec.rs` pass unchanged.
- [ ] A session whose frames have 300 colours each is refused at the first
      such frame with today's text.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: indexing and joining, and the 256 bounds.
- Integration: `clip` and `compare` on the test game, bytes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
