---
id: "3367"
title: "gilrs' platform facts, read from each system's controller documentation"
type: research
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-05
---

# 3367 — gilrs' platform facts, read from each system's controller documentation

## Context

`tools/platform-facts.ron` (3365,
[ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md))
holds what each device crate a backend is built on calls on each system, the vendor's
documentation of it and the guard of each behavior the backend relies on.
`shuyi-app` reads controllers through `gilrs` and `gilrs-core`, whose entries say
`Unread("3367")`: nobody has read what they call against Windows', Linux's and Apple's
documentation of controllers. 3365 found what that costs for sound: a pad that goes
and comes back (unplugged, asleep, out of Bluetooth range) is the same moment a
player meets.

## Nick input

None.

## Scope

**In:**
- What gilrs and gilrs-core, at their locked versions, call on Windows (XInput,
  Windows.Gaming.Input), Linux (evdev, udev) and macOS (the Game Controller framework,
  IOKit HID) for a pad's arrival, its loss and its return, read from Microsoft Learn,
  the kernel's documentation and Apple's developer documentation. Which calls a
  library makes may be read from its source to know what to look up (ADR-0202);
  nothing of it is copied.
- For each behavior the backend relies on: a fact with its pages and its guards, and
  a guard written where one is missing (a test of `shuyi-app`'s pad handling over a
  pad lost and back).
- `gilrs` and `gilrs-core` as `Read` entries.

**Out (do not do):**
- SDL3 pads (2402, parked).
- Sound (3365, 3366).

**Estimated size:** about 300 lines (facts 150, tests 100, docs 50).

## Implementation steps

1. List what gilrs calls on each system for a pad's arrival, loss and return.
2. Read each in the vendor's documentation; write each fact with its pages.
3. Name or write each fact's guard.
4. `gilrs` and `gilrs-core` read; `cargo xtask check-layers` passes.

## Acceptance criteria

- [x] `gilrs` and `gilrs-core` are `Read` in `tools/platform-facts.ron`, each fact with the vendor's page and a guard that is there.
- [x] Each behavior the pages contradict in the backend is fixed or has its own ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a pad lost and back, as `shuyi-app` sees it.

## Completion notes

What was done:

- Read what gilrs 0.11.2 and gilrs-core 0.6.8 call on each system for a pad's
  arrival, loss and return, from their source (ADR-0202), and looked each up in
  the vendor's pages. Two of the ticket's names were not what the locked
  versions call: gilrs' default feature is `wgi`, so Windows is
  Windows.Gaming.Input's `RawGameController`, not XInput; and macOS is IOKit's
  `IOHIDManager`, not the Game Controller framework. Linux is udev's monitor
  and evdev, as the ticket said.
- `tools/platform-facts.ron`: `gilrs` and `gilrs-core` are `Read`, each at
  its locked version. gilrs-core has the system facts: Windows' removal and
  `NonRoamableId` (a pad back on the same port takes its old slot), Windows'
  undocumented focus, Linux's udev monitor and evdev (a loss is the monitor's
  remove only, and a pad back takes the slot of a lost pad with the same
  bus, vendor, product and version), and macOS' matching and removal
  callbacks (a pad back is always a new pad). gilrs has
  Windows' arrival: `RawGameControllers` is empty at the start, "even if they
  are already connected".
- Guards: four new tests in `crates/app/src/pads.rs`
  (`a_pad_lost_and_back_under_its_id_is_let_go_then_heard_afresh`,
  `a_pad_lost_and_back_between_two_frames_is_let_go_of`,
  `a_pad_back_under_a_new_id_is_a_new_pad`,
  `a_pad_first_listed_after_the_start_is_heard_as_one_plugged_in`), and the
  existing focus, removal and start tests. `shuyi-app` reads the connected
  pads' states each frame, never gilrs' events, so a pad that arrives late,
  goes, or comes back under its old id or a new one is a pad listed, left out
  or listed again. No page contradicts that.
- `docs/platform-backends.md`: a pad that comes back may have its old
  `PadId` or a new one.

Deviations:

- The ticket estimated about 300 lines; the facts took fewer, because the
  backend needed no change.
- What the pages contradict is in gilrs, not in the backend. gilrs-core lists
  Windows' controllers on its own thread and sends their reading changes
  whether or not `RawGameControllerAdded` came. A press heard before that
  makes gilrs index a pad it hasn't made, and panic. Microsoft's list,
  empty at the start, opens that window for a pad plugged in before the game
  started. Found by reading, never seen: ticket 3368 makes it happen or shows
  it can't, and fixes it here.
- gilrs-core's resync after Linux's `SYN_DROPPED` (the events dropped up
  to the next `SYN_REPORT`, then the state read with `EVIOCG*`, as the
  kernel's event codes ask) was read but isn't a fact: it isn't a pad's
  arrival, loss or return, and no test here can reach it without a device.
  No ticket: `shuyi-app` reads states, not events, and an overrun is not a
  moment this ticket's facts are about.
- No sign-off: no page gives a test for controllers as Microsoft's gives for
  sound, and the facts' guards are tests of `shuyi-app`'s side. That gilrs
  reports each pad as these pages say is checked by no machine here.

Book: none, no public item changed: the facts file and three tests of
`shuyi-app`'s private pad handling.

Skills: none, no schema, template, format or problem code changed.

Nothing in the game must change: no behaviour changed (`gh search code --repo
ibasho-corp/visions-of-shuyi 'PadRemoved'` and `'PadId'` find the game's
copy of the old `ui` crate and its docs, which `from_pads` already serves).

Coordinated: local_80f89614-f148-43be-aba6-40b6400abddf told (3906, #844).
The CPAL session for 3366, which writes `tools/platform-facts.ron` too, names
no ticket where `cargo xtask tickets peers` reads it and wasn't told; the two
change different entries.

Follow-ups: 3368
