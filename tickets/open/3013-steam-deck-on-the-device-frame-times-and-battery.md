---
id: "3013"
title: "Steam Deck on the device: measure the bench scenarios' frame times and the idle power draw, and calibrate the steam-deck budgets"
type: research
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3008", "3012", "3340"]
nick_input: setup
completed:
---

# 3013 — Steam Deck on the device

## Context

[ADR-0008](../../docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§6. The `steam-deck` budgets are provisional:

- p99 frame time ≤ 16.7 ms, with no frame over 33 ms;
- 3 s to start;
- at most 8 W of device draw on an idle battle map, which is about five
  hours on the 40 Wh LCD model.

A 2D game should meet the frame time easily. Battery is where a careless
engine shows: drawing every frame at full speed when nothing changed, or
a busy loop. This ticket measures on a real Deck and records the numbers
in `docs/targets/steam-deck.md`. It also gives the `steam-deck` exporter
(3012) the run step 3004 defines, so a session puts a build on the Deck
and starts it from the computer over SSH.

The bench scenarios (3008) run on the headless backend. The mode that
plays one in a window at a player's pace is 3340's `measure` feature, with
its `wall-report`. It gives two times a frame needs apart: the interval
between presents, and the busy time (`frame_us` minus `present_us`). Under
the display's cap the interval reads one refresh however cheap the frame
is, so it can't set `frame_instructions`; only the busy time can. If 3340
splits, its desktop half is all this ticket needs.

Amended 2026-12-22 (audit): frame times come from 3340's measured build
and not from MangoHud, and the instruction budget from the busy time.

## Nick input

**Setup:**

1. This needs a Steam Deck. If you don't have one, this ticket waits.
2. Put the example on it. The session will give the exact steps from
   `docs/targets/steam-deck.md` (3012): either the SteamOS Devkit Client
   from Windows, or copying the folder over and adding it as a non-Steam
   game in desktop mode. Or, once: in desktop mode, set a password with
   `passwd` in Konsole, turn on SSH with `sudo systemctl enable --now
   sshd`, and read the Deck's address in its network settings. The
   session then puts the example on the Deck and starts it with `shuyi
   export steam-deck --run --host deck@<address>`.
3. Say which model it is (LCD or OLED).

**Sign-off:** play the example on the Deck for five minutes in handheld
mode, and say whether the text is comfortable to read and whether it
feels smooth.

## Scope

**In:**
- **Run from the computer.** `shuyi export steam-deck --run --host
  <user@address>` (3004's run step) copies the package to
  `~/shuyi/<game>/` on the Deck with the system's `scp` (OpenSSH;
  Windows 11 ships the client) and unpacks it. It starts the launch
  script with the system's `ssh` in the Deck's desktop session, and
  prints the game's stdout and stderr until the game exits or the
  command is stopped. A missing `ssh` or a refused login says how to set
  it up. `docs/targets/steam-deck.md` gains this route beside the
  SteamOS Devkit Client. If it passes about 600 changed lines, it goes
  to a follow-up ticket (After MVP, `30xx`, written with the
  `write-ticket` skill), with its criterion below, and this ticket's
  measurements use the Devkit Client.
- **Frame times.** `shuyi export steam-deck --bench` builds the package
  with 3340's `measure` feature and `SHUYI_TARGET=steam-deck`, since the
  run step starts it in the desktop session, where 3012 picks the
  desktop's profile. With `--run --host` it plays every bench scenario
  five times: it copies each scenario's measure plan, sets
  `SHUYI_MEASURE` and `SHUYI_PERF`, and copies the trace back. `bench
  --wall`'s summary then reads those traces: it needs a way to take
  existing trace files, since it didn't run the program itself. Record the
  refresh rate: an OLED Deck may not run at 60 Hz.
- **Either order with 2718** (the RTS budgets): if 2718 is done, its
  four `rts-*` scenarios are among the bench scenarios run here, and
  the report gives `rts-battle-5k`'s p99 against its goal of 16.7 ms.
  If not, nothing to do (2718 runs them on the Deck when it lands).
- **Power.** Read the battery draw from the performance overlay (level
  4) or MangoHud's battery field, on an idle battle map, for five
  minutes, with the screen at 50 % brightness and Wi-Fi on. Record the
  mean. Use the plain package: the `measure` feature turns the debug tools
  on, which cost power.
- **Start-up**, from launch to the title screen, on the plain package too.
- **The report** in `docs/targets/steam-deck.md`:
  - per scenario, the interval's and the busy time's p50, p99 and worst
    frame, and the dropped frames;
  - the power draw and the start-up;
  - the model, the refresh rate and the SteamOS version.
- **Calibration.** Set the profile's budgets from the measurements. The
  interval's p99 and the dropped frames are the check against 16.7 ms.
  `frame_instructions` comes from the busy time over CI's instruction
  count of the same scenario at the same commit, applied to 16.7 ms with
  20 % headroom, taking the scenario with the worst ratio.
  **Either order with 3338:** if 3338 is done, `targets/steam-deck.ron`
  is `status: Preview`: set it to `Supported` in this PR, and write the
  run under `## On the device` in `docs/targets/steam-deck.md` (the
  model, the SteamOS version, the date); if not, keep it `Supported` and
  write the run under that heading, and 3338 keeps it so. A budget that
  doesn't hold (a frame time, the start-up or the idle draw) gets its
  follow-up ticket, as the idle-draw bullet below says, not a demotion.
  **Either order with 3342:** if 3342 is done, set
  `targets/steam-deck.ron`'s `startup_instructions` from the measured
  start-up's ratio, as `frame_instructions` is set; if not, nothing to
  do (3342 adds the budget, derived from `startup_ms`, provisional).
  **Either order with 3009** (bots think in slices): if 3009 is done,
  its search scenario is one of the bench scenarios, and
  `budgets.think_units_per_frame` is set from it the way 3011 sets
  `playdate`'s, against 16.7 ms; if not, nothing to do (3009 sets it
  from this report).
- **What 3012 could not see without a Deck**, checked in the same sitting:
  in Game Mode the plain `linux` package starts with the Deck's profile
  (full screen, the Deck's buttons in the help), and in Desktop Mode with
  the desktop's. Then hold a direction, put the Deck to sleep for a
  minute and wake it: the log has 3012's line, the music plays and
  nothing is held. A failure gets a ticket.
- **Either order with 3345:** if 3345 is done, measure the idle draw
  twice, with the game's rest on (`GameSettings::REST` at its default)
  and with `Rest::NEVER`, and record both in `docs/targets/steam-deck.md`;
  an idle draw over 8 W with the rest on gets a follow-up ticket. If
  not, measure as now; an idle draw over 8 W is 3345's case, so write no
  new ticket for it, and name the number in 3345's Context.

**Out (do not do):**
- optimizing (follow-up tickets);
- Deck Verified submission (the game's 0903).

## Implementation steps

1. Write the `steam-deck` run step and `--bench`, their tests and docs,
   and start the example on the Deck with them.
2. Write the measuring steps in the docs, so they can be repeated.
3. Measure, report and calibrate.
4. Write the follow-up tickets for any misses.

## Acceptance criteria

- [ ] `docs/targets/steam-deck.md` has every scenario's interval and busy
      time, the power draw, the refresh rate and the model.
- [ ] The budgets are set from the measurements, and the PR shows the
      arithmetic: for `frame_instructions`, the busy time, the instruction
      count and their ratio.
- [ ] The completion notes say what the profile and sleep checks showed in
      Game Mode and in Desktop Mode.
- [ ] `shuyi export steam-deck --run --host` starts the example on the
      Deck, and its output reaches the terminal (Completion notes).
- [ ] Nick's sign-off is recorded.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the `scp` and `ssh` commands the run step builds from `--host`
  and the game's name, with `--bench` and without, and the message when
  `ssh` is missing; the summary of a checked-in trace file.
- Manual: the run on the Deck, and the measurements.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
