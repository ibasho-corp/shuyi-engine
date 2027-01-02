---
id: "4522"
title: "clip and compare write an APNG when a GIF can't hold the colours, and their refusals name only what they take"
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

# 4522 — clip and compare write an APNG when a GIF can't hold the colours, and their refusals name only what they take

## Context

Found by the audit of 2026-12-22.

A GIF frame holds 256 colours, and the engine never quantizes one (2589,
done). `clip` and `compare` write only GIFs: `write_gif`
(`crates/cli/src/contract/clip.rs:397`) always calls `encode_gif`
(line 411). A game that shows more than 256 colours in a frame, or a pixel
that isn't opaque, is refused with `SH3004` after its whole replay has been
played and painted:

> the GIF: frame 1 has 257 colours, more than the 256 of a GIF: write it
> with --apng

That advice is `frame-png`'s. The text is made in `codec::palettes`
(`crates/cli/src/codec.rs:191-211`), which `frame-png` and the clips
share. `clip` and `compare` have no `--apng`: `clip_arg` (`clip.rs:715`)
doesn't know it, and `game_arg` (`game.rs:103`) answers `unknown option:
--apng`. Over MCP there is no such field either. An agent that does what
the error says gets a second error.

`compare` is refused sooner than `clip`: it puts two frames in one
picture, so two halves that each fit can fail together.

What exists today: `frame-png --every S --count N --apng` writes up to 64
frames after a script. It takes no span, the MCP tools don't offer it, and
there is nothing like it for `compare`. `encode_apng` (`codec.rs:24`) and
`decode_apng` are there and tested.

How often a game passes 256 colours in a frame isn't measured. 2589 judged
that a 2D game's frame almost always fits. Painted backdrops, sprites at
half opacity and shaded light are the likely cases.

A search of `tickets/done` finds no earlier fix of an error that names
another command's option. The class here is the codec's text: every caller
of `encode_gif`.

**From 4016 (done):** `clip` and `compare` write their GIF with
`codec::encode_delta_gif`, and the refusals' texts are in `not_opaque` and
`too_many`, which it shares with `encode_gif`. Write the clip's APNG with
the changed-rectangle writer, `codec::encode_delta_apng`, not
`encode_apng`; `decode_apng` composes its partial frames.

**Either order with 4091:** if 4091 is done, its indexed frames are refused
past 256 colours as they are painted, and an APNG needs RGBA frames again;
if not, nothing to do here (4091 does it).

## Nick input

None.

## Scope

**In:**
- The codec says why a GIF was refused as a type, and each command words
  its own advice.
- `clip` and `compare` write an APNG when `out` ends in `.png` or `.apng`
  (any case). Any other name is a GIF, as today.
- With no `out` given and frames a GIF can't hold, they write `clip.png`
  or `compare.png` as an APNG and say so in `limits`, so the first call
  succeeds. With a name that asks for a GIF they still refuse.
- No new flag and no new schema field: `out` says it, and the answer's
  `gif.out` names the file. The field keeps its name, `gif`, so nothing
  breaks; its doc says it may be an APNG.

**Out (do not do):**
- Quantizing or dithering colours.
- Faster or smaller encoding (4016), and `frame-png`'s own flags (3446).
- Refusing before the replay plays: only the painted frames show their
  colours.

## Implementation steps

1. `crates/cli/src/codec.rs`: add `pub(crate) enum GifRefusal`:
   `NotOpaque { frame }`, `TooManyColours { frame, colours }` and
   `Other(String)` for sizes and the encoder's errors. Its `Display` says
   what is wrong and gives no advice. `palettes` and a new
   `pub(crate) fn gif_of(frames, every) -> Result<Vec<u8>, GifRefusal>`
   return it.
2. The public `encode_gif` keeps its signature and its texts, so nothing
   breaks: it calls `gif_of` and adds `: write it with --apng` to the first
   two reasons. `frame-png` goes on calling it, and
   `frame_png/tests/capture.rs:351` and the codec's own tests pass
   unchanged. No other command may call it: `clip.rs` calls `gif_of`.
3. `clip.rs`: rename `write_gif` to `write_clip`. Choose the format from
   `out`'s extension. For an APNG call `encode_delta_apng` with the stride (at
   most `MAX_STRIDE`, 600, so it fits a `u16`). For a GIF refused for its
   colours, the advice is `give an out that ends in .png`. For no `out`, fall
   back as the scope says and return the limit.
4. The `max_bytes` refusal (line 413) says `the clip is N bytes`, for both
   formats.
5. The usage text, the docs of `ClipInput::out`, `Gif` and the `CLIP` and
   `COMPARE` descriptions in `crates/cli/src/mcp.rs:1202-1213`. Keep them
   short: `TOOLS_LIST_BUDGET` only goes down. Regenerate the schemas.
6. `docs/contract.md` (*clip*, *compare* and their `SH3004` lines), the
   book's `tools-for-agents.md` around line 153, and the `shuyi-test`
   skill's paragraph on clips.

## Acceptance criteria

- [ ] On a session whose frames have 300 colours, `clip` with `out:
      "a.png"` writes a file whose `decode_apng` frames equal the frames
      painted and whose delays are the stride's.
- [ ] The same session with no `out` writes `clip.png`, answers `ok: true`,
      and a limit says why it isn't a GIF.
- [ ] The same session with `out: "a.gif"` is `SH3004`, writes nothing, and
      the text says to give an `out` that ends in `.png`.
- [ ] `compare` whose halves have 200 colours each, all different, does the
      same three things.
- [ ] **Guard:** a test takes the refusal of `clip`, `compare` and
      `frame-png` for each `GifRefusal`, finds every `--flag` in its text,
      and checks that the same command's parser takes it.
- [ ] A clip that fits in 256 colours, with a name that doesn't end in
      `.png` or `.apng`, writes the same bytes as before (the existing
      digest tests).
- [ ] The completion notes have `Behaviour:` lines: an `out` that ends in
      `.png` or `.apng` is now an APNG (it was a GIF under that name), and
      a clip with no `out` may be `clip.png`.
- [ ] `the_tool_list_stays_under_its_budget` (`crates/cli/src/mcp/tests.rs`)
      passes with the budget not raised.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `codec.rs`'s refusals by variant; the format chosen for `a.gif`,
  `a.PNG`, `a.apng`, `a` and none.
- Integration: a fake session that paints 300 colours
  (`crates/cli/src/contract/fake.rs` has one to build on), through `clip`,
  `compare` and the MCP host.

## Completion notes

*(Filled in by the session that completes the ticket.)*
