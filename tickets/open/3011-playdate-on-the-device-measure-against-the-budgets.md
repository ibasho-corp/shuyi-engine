---
id: "3011"
title: "Playdate on the device: run the bench scenarios on Rev A or Rev B hardware, record frame times and memory, and calibrate the playdate budgets"
type: research
milestone: "Engine: Playdate"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3007", "3008", "3010", "3028", "3090", "3394"]
nick_input: setup
completed:
---

# 3011 — Playdate on the device

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

[ADR-0008](../../docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§6. The `playdate` budgets are provisional:

- 30 fps held, with p99 ≤ 33.3 ms and no frame over 50 ms;
- 2 M x86 instructions per frame;
- 10 MB of heap;
- a 40 MB package;
- 5 s to start.

CI measures x86 instruction counts (3008), which are only a proxy. This
ticket runs the same scenarios on a real Playdate. It writes the real
numbers into `docs/targets/playdate.md`, and sets the instruction budget
from the measured ratio, so that from then on CI catches a change that
would drop the device below 30 fps. That is Nick's "run at a good fps",
as a number that a gate keeps.

Nick's Playdate is a Rev B, and the game has run on it (game#1026,
game#1055, game#1057, game#1078). Read those numbers as a direction
only: they are the game's own front end, in October builds. In a battle
`Game::frame` took 18.2 ms at the least, 25.5 on average and 432 once, at
27.3 frames a second (game#1057). With fights on the screen, render and
copy took 136 to 169 ms on average (game#1078). Reading every data file
took 3.7 s (game#1026). They suggest 2 M instructions a frame is too
generous.

**Measure the draw a player's build runs.** The run report's draw phases
change it: with `RunReport::phases` on, the backend draws every changed
frame whole through `onebit::render_marked`, where a shipped game redraws
only the changed tiles through `render_changed`
(`crates/playdate/src/display.rs:265-285`). A moving 16 × 16 sprite
touches at most 12 of the screen's 750 tiles of 8 × 16 (3 × 2 where it
was and 3 × 2 where it is), so a phases build's times would set a wrong
budget.

The bench's Playdate counts are of the device's own draw since 3394.
Before it, the hook drew the whole screen with `to_one_bit` every frame,
so a ratio of device ms to those counts compared two different jobs.
`frame_instructions` is set from that ratio, so 3394 is a blocker.

Amended 2026-12-22 (audit): frame and draw times come from runs with the
phases off, a second run gives only the split between phases, and the
ratio is taken against counts of the same draw.

## Nick input

**Setup:**

1. Nothing to buy: your Rev B Playdate is the one the game ran on.
2. Connect it by USB, unlock it, and keep it on the home screen.
3. In *Settings → System*, read out the version and serial. Rev A and
   Rev B differ in memory speed, and the session records which one this
   is.

**Sign-off:** play the example on the device for two minutes, and say
whether it feels smooth. The numbers are the gate, but your eye is the
check on the numbers.

## Scope

**In:**
- **A bench build.** `shuyi export playdate --bench` builds the example
  with the bench scenarios (3008) built in. Each scenario runs from a
  menu, and the build turns on the run report with the phases **off**
  (`main!(start, report = RunReport::new())`, from 3090: it gives the
  times of `App::frame` and of the draw and flush, and the stack mark),
  adding only per-frame times and the peak heap over the SDK's console
  log. Every time, dropped frame and calibration comes from these runs. A
  second build with `.phases(true)` runs each scenario once more, only for
  the split between the draw's phases, and its table says that each
  changed frame was drawn whole.
  **From 2919 (done):** the peak heap is logged twice,
  the load's (up to the game's first frame) and the play's (after it): on
  first read a load's peak sets the whole run's (ADR-0128 §2, 2906's
  0.6 MB for a 40 MB pack), so the two are told apart.

- **Collecting the log** over USB, with the SDK's tools (the Simulator's
  device console, or `pdutil`; record which one works on Windows).
- **Run on the device from the computer.** `shuyi export playdate --run
  --device` (3004's run step, beside 3010's Simulator run) installs the
  `.pdx` and starts it over USB through the SDK's `pdutil` (its install
  and run commands, checked in the SDK's docs on the day). Then it
  prints the device's console log by the route *Collecting the log*
  finds. A missing device or SDK says how to fix it. The bench steps use
  it.
- **The report** in `docs/targets/playdate.md`, per scenario:
  - frame time p50, p99 and the worst frame;
  - dropped frames (frames over 33.3 ms);
  - peak heap, during the load and in play;
  - the pack's size, and whether it was read whole (`pack()`) or file by
    file (3315's `pack_layer`), against the 10 MB heap;
  - the stack's high-water mark (3028's `stack_high_water()`), which
    also shows that the load ran on the heap stack (the device check
    3028's acceptance criteria leave here);
  - start-up to the title screen;
  - the `.pdx` size;
  - the hardware revision and the SDK version.
- **Calibration:**
  - `frame_instructions` becomes (measured device ms ÷ x86
    instructions) applied to 33.3 ms, with 20 % headroom, taking the
    scenario with the worst ratio;
  - the x86 count must be of the same draw as the device's, as 3394 makes
    it. Read hello-grid's bench hook (`examples/hello-grid/src/tools.rs`)
    first. If it still draws something else (other pictures, say), say so
    beside the ratio and leave `frame_instructions` provisional;
  - at least one scenario is as heavy as the game's battle (its
    `Game::frame` above), with the update and the draw timed apart (the
    report's *Draw and flush* line, phases off, gives the draw). A light
    scene alone would set the budget too high;
  - **Either order with 3009:** if 3009 is done, set
    `think_units_per_frame` from the measurements; if not, 3009 sets it
    from them.
  - **Either order with 3338:** if 3338 is done, `targets/playdate.ron`
    is `status: Preview`: set it to `Supported` in this PR, and write
    the run under `## On the device` in `docs/targets/playdate.md` (the
    hardware revision, the SDK version, the date); if not, keep it
    `Supported` and write the run under that heading, and 3338 keeps it
    so. A scenario that misses 30 fps gets its follow-up ticket
    (below), not a demotion.
  - **Either order with 3342:** if 3342 is done, set
    `targets/playdate.ron`'s `startup_instructions` from the measured
    start-up's ratio, as `frame_instructions` is set; if not, nothing
    to do (3342 adds the budget, derived from `startup_ms`,
    provisional).

  The PR carries the measurements that justify every number it changes.
- **Either order with 3849:** if 3849 is done, time the load of the
  engine's small baked kinds (text, palette, font atlas) on the device
  too, as text and baked, and write both in the report for its rule; if
  not, time them here anyway, and 3849 reads them.
- **If a scenario misses 30 fps.** Write a ticket per cause found (for
  example, the 1-bit conversion, the scene build, or the bot), each with
  its measurement. Don't fix them here.

**Out (do not do):**
- optimizing (follow-up tickets);
- the report a shipped game keeps (the loading card and first frame,
  slow reads, the minute's frame and stack figures, the draw's phases):
  3090, split out of this ticket by the game/engine boundary audit of
  2026-11-03 so `game#1170` needn't wait for a device;
- the game's own content (its Playdate tickets run it; game#1170 moves
  its front end onto this backend, and may use the same sitting);
- reading the pack file by file (3315). **Either order with 3315:** if
  3315 is done, the bench build reads its pack with `pack_layer` and the
  report says so; if not, it reads it whole, and the report says that.

## Implementation steps

0. Before any bench code: export Hello, Grid with the run report on,
   start it on the device and play two minutes. Record the start time,
   the frame times and any crash. If it crashes, fix that first.
1. Add `--bench` and `--run --device` to the exporter, and the in-game
   scenario menu.
2. Run every scenario five times with the phases off, and keep the median
   run of each. Then run each once with the phases on.
3. Write the report and calibrate the profile.
4. Write the follow-up tickets.

## Acceptance criteria

- [ ] `shuyi export playdate --run --device` installs and starts the
      example on the device, and its log reaches the terminal
      (Completion notes).
- [ ] `docs/targets/playdate.md` has every scenario's numbers, with the
      hardware revision and the SDK version. Its frame and draw times are
      from runs with the phases off, and the phases have a table apart.
- [ ] The `playdate` profile's budgets are set from the measurements, and
      the PR shows the arithmetic, or says why `frame_instructions` stays
      provisional.
- [ ] `targets/playdate.ron` is `status: Supported`, with the run
      recorded under `## On the device`, and a follow-up ticket exists
      for each scenario that misses 30 fps.
- [ ] Nick's sign-off is recorded in the completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Hardware runs above measure/calibrate performance; the bench gate
  (3008) enforces the result. The report's own tests are 3090's.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
