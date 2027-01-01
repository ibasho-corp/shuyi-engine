---
id: "4751"
title: "CI's check that a game runs while its sounds load no longer fails on a slow machine: it times the game's own frames"
type: bug
milestone: 0.2.0
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4751 — CI's check that a game runs while its sounds load no longer fails on a slow machine: it times the game's own frames

## Context

`web-render`'s step *A game with many sounds runs while they load* (ticket
4634, [ADR-0303](../../docs/adr/0303-the-sound-bank-loads-while-the-game-runs.md)
§11) failed when two frames lay more than 100 ms apart. It failed good
changes: #1276 (102.5 ms), #1246 (105.3 ms) and `main` itself (run
53112005246, 127.7 ms), each 0.43 to 0.44 s after the first frame and each
on a run whose first frame was slow too.

No earlier ticket fixed this: the check is from 4634.

## Nick input

None.

## Scope

**In:**
- Find what the 0.44 s spot is.
- A stall of the machine no longer fails the step. Work of the game's own in
  a frame, and a sound output opened after the first frame, still do.

**Out (do not do):**
- Changing how the engine loads sounds.
- A higher limit on the same measure.

## Implementation steps

1. Read CI's logs, then trace the page in Chromium held to one core.
2. `tools/web-check/check.py`: measure what the cause can't touch.
3. Tests, fixtures, `crates/cli/web/README.md`, the step in `ci.yml`.

## Acceptance criteria

- [x] The cause of the stall is found, or the notes say it isn't.
- [x] One slow boot alone passes, and a page slow at every boot fails, by tests.
- [x] The `frame-gap` fixture still fails.
- [x] A sound output opened after the game's first frame fails, however quick.
- [x] `gates --fast` passes locally.

## Tests required

- Unit: `tools/web-check/test_check.py`.
- Integration: the fixtures, and the step itself in CI.

## Completion notes

**What the stall is.** Not the game's work. 24 logs of CI fall in two groups:
six runs with a first frame of 104.7 ms or more had gaps of 66 to 128 ms,
0.32 to 0.47 s after it, and the 18 others 19 to 54 ms. Headless Chromium on
Windows, held to one core, gave three gaps over 80 ms in 23 boots: 84 ms
(0.31 s after the first frame), 92 ms (0.43 s) and 114 ms (5.3 s). The game's
frames in the boots traced stayed short. In the 84 ms one the game's frame
took 8 ms, and the page's thread then waited for the processor while the
browser's threads decoded the sound files they were asked about and compiled
the wasm a second time (about 350 ms of work, which begins with the game's
first frames). The 114 ms was a delayed task of the browser's own. That CI's
machines stall for the same reason is inferred from the same spot and the
same slow runs: no trace was made there.

**The new rule** (`check.py boot --max-frame 50`):
- It times each of the game's frames, from its start to its end, and not the
  gap to the next. Over 50 ms fails. The good page's longest was 39 ms
  held to one core, and 19 ms with the processor slowed three times.
- A sound output opened after the game's first frame fails at any speed: it
  is an order of events, not a time.
- Over 250 ms between two frames still fails, for what holds the page
  outside a frame.
- A page that is only too slow is opened again, in a browser of its own,
  three times in all, and fails if it is so each time. The browser is new
  because one that has run the page may open its output faster.

**Why it still catches what 4634 guards.**
- *Files decoded in one frame.* With the 4 ms share of a frame set to no
  limit, the longest frame is 46 to 53 ms on this fast machine, and 139 to
  156 ms slowed three times. The old limit passed the first and failed the
  second; the new one is stricter.
- *The output opened late.* The `late-output` fixture fails. 4634's own
  128 ms in CI (run 52977595752) was counted from the loading card, not from
  the game's first frame, so its first frame, 78.8 ms, was the card's. It
  was most likely the game's first frame itself, which 4634 then left out of
  the check, and which is still only printed. So neither rule judges it.

**What is a little looser:** work outside the game's frames, in a timer or a
message, that holds the page for 100 to 250 ms passes now. The sounds load in
the frames alone.

**Tested:** `test_check.py` here with a stand-in for Playwright, which isn't
installed; both fixtures, the good page and the changed one in Chromium
with the script `check.py` puts in the page, driven by a throwaway script.
**Not tested here:** `check.py` from end to end, its new browser for each try
included. CI's `web-render` runs it.

ADR-0303's status line points here; its decision is as it was.

Guard: `test_a_slow_boot_alone_passes`, `test_a_wait_between_frames_that_did_little_passes` and `test_a_page_slow_at_every_boot_fails` in `tools/web-check/test_check.py`, and the `frame-gap` and `late-output` fixtures

Book: none, a check of the engine's own CI.

Skills: none, no schema, template, format or problem code changed.

No break.

Follow-ups: none
