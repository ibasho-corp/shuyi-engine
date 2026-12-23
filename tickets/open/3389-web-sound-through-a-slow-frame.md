---
id: "3389"
title: "Web sound plays through a slow frame, if a recording shows that one cuts it today"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3389 — Web sound plays through a slow frame

## Context

In the browser the whole game runs on the page's one thread, the sound's
mixer included. `crates/cli/web/sound.js` keeps an `AudioWorklet` a few
blocks ahead of what is heard: `top_up` (line 169) calls Rust's
`shuyi_sound_fill` on the page's thread, and the worklet plays silence
once its blocks are gone. So a frame that takes longer than the lead
should cut the music.

The lead is `FEWEST_LEAD_BLOCKS`, 4 blocks of 256 frames, about 23 ms at
44.1 kHz. Each dry spell adds a block, up to `MOST_LEAD_BLOCKS`, 16
blocks or about 93 ms. A level that loads for 200 ms is past both.

**This is read from the code. Nobody has recorded it.** So the first step
is a recording, and the ticket ends there if there is nothing to hear.

The lead costs on the other side too: a sound is heard that much later.
`tools/sound-parity/budget.ron` (lines 464-467) records 51 to 54 ms of
latency in the browser, against 28 to 30 on the old library (calibration
run 50490312851). So a longer lead for everything is no answer.

[ADR-0075](../../docs/adr/0075-in-house-sound-output-cpal-beside-quad-snd-a-worklet-fed-by-messages-and-a-virtual-endpoint-for-windows-evidence.md)
chose this shape, and doesn't say what a slow frame does to it.

**Either order with 3331:** if 3331 is done, the change goes in the plugin and the Rust side as it left them; if not, 3331 carries this ticket's shape over (its *Sound output*).

**Either order with 4181:** if 4181 is done, `Backend::played` must stay
true to what is heard: leave out of it the music sent ahead that the
worklet hasn't played; if not, nothing to do (4181 subtracts it).

A gap also leaves the music clock ahead of the music by the gap's length,
which 4181 mends. So a fix here that removes the gap removes most of that
error too.

Amended 2026-12-22 (audit): the music clock's side of a gap is 4181's.

## Nick input

None.

## Scope

**In:**
- **Record first.** A browser test (`tools/web-check`) plays music and a
  loop, blocks the page's thread for 50, 100 and 300 ms, and measures the
  gaps in what the worklet put out. Run it on today's code.
  - If 50 ms shows no gap and the others none that can be heard, close
    the ticket with the recordings in the notes and keep the test.
- **Then the fix**, the smaller shape first:
  1. Music and long loops are sent far ahead (half a second, say) as a
     stream of their own, and effects keep the short lead. A pause, a
     stop, a fade or a change of rate drops what was sent and sends it
     again from the frame that is heard.
  2. Only if the first can't hold: the mixer runs as a small wasm of its
     own inside the worklet.
- An ADR that amends ADR-0075 with the shape chosen and its numbers.

**Out (do not do):**
- Other browsers than CI's Chromium: 3507.
- The port to `wasm-bindgen`: 3331.
- Any change to the sound on the desktop.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

**Split:** past 1,100 lines, or if the second shape is needed, stop with
the test and the recordings landed and write the fix as a new ticket.

## Implementation steps

1. The test and its recordings on today's code. Decide whether to go on.
2. Two streams in `sound.js`' ring and in `crates/sound-out/src/web.rs`,
   and the mix split in music and effects.
3. Commands that change music already sent: the frame heard, the drop,
   and the new blocks.
4. The ADR and the comments at the head of `sound.js`.

## Acceptance criteria

- [ ] The notes give the gaps measured on the code before this ticket, at
      50, 100 and 300 ms.
- [ ] After the fix, music and loops have no gap at 300 ms (the test), or
      the ticket closed at step 1 with its evidence.
- [ ] The mean latency in the browser is no higher than 54 ms, and the
      notes say what it would take to get back to 30.
- [ ] A pause, a fade, a loop's region and a change of rate behave on the
      web as before: heard within the latency above (tests).
- [ ] Guard (AGENTS.md rule 14): the browser test runs in CI beside the
      other `tools/web-check` ones.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Browser: the blocked page, at the three lengths.
- Unit: the ring with two streams (`tools/sound-parity/ring_test.js`), and
  a drop in the middle of what was sent.
- The sound gate's web cells pass.

## Completion notes

*(Filled in by the session that completes the ticket.)*
