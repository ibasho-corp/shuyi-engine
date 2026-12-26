---
id: "3366"
title: "CPAL's Linux and macOS platform facts, read from ALSA's and Apple's documentation"
type: research
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-05
---

# 3366 — CPAL's Linux and macOS platform facts, read from ALSA's and Apple's documentation

## Context

3365 found that the Windows sound output was built from CPAL's documentation alone.
CPAL's says a stream on the default device "may follow it or may be lost"; Microsoft's
documentation says what CPAL 0.18's default device is on Windows (automatic stream
routing through `ActivateAudioInterfaceAsync`), and its own test of it is a player's
unplugging headphones. Nobody read it, and the output went silent at a replug.
`tools/platform-facts.ron` now holds, for each device crate, what it calls on each
system, the vendor's page and the guard of each behavior the backend relies on
([ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md)),
and `cargo xtask check-layers` fails a crate read at another version than locked.

CPAL's Windows facts are there. Its Linux and macOS ones aren't: the entry says
`unread: [("linux", "3366"), ("macos", "3366")]`. ADR-0142 (Linux) and 3360 (macOS)
cite no vendor page, the same gap.

## Nick input

None.

## Scope

**In:**
- What CPAL 0.18.2 calls on Linux (ALSA's `default` PCM through `alsa`) and on macOS
  (Core Audio's default output device through `coreaudio-rs` and `objc2-core-audio`)
  for a stream's open, its loss and a default that changes, read from the ALSA
  library's API reference and Apple's developer documentation. Which calls a library
  makes may be read from its source to know what to look up (ADR-0202); nothing of it
  is copied.
- For each behavior the backend relies on: a fact in `tools/platform-facts.ron` with
  its pages and its guards (the `device-loss` cells, tests in `crates/sound-out`), and
  a guard written where a behavior has none.
- A behavior the pages contradict in the backend: fixed here if small, or its own
  ticket.
- CPAL's entry's `unread` emptied.

**Out (do not do):**
- Windows (3365 read it).
- Controllers (3367).

**Estimated size:** about 250 lines (facts 120, tests 80, docs 50).

## Implementation steps

1. List what CPAL 0.18.2 calls on Linux and macOS for a stream's open, its errors and
   the default device.
2. Read each in ALSA's and Apple's documentation; write each fact with its pages.
3. Name or write each fact's guard.
4. Empty `unread`; `cargo xtask check-layers` passes.

## Acceptance criteria

- [x] CPAL's entry in `tools/platform-facts.ron` has its Linux and macOS facts, each with the vendor's page and a guard that is there, and no `unread`.
- [x] Each behavior the pages contradict in the backend is fixed or has its own ticket.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a guard written for a behavior that had none.

## Completion notes

**What was done.** CPAL 0.18.2's ALSA and Core Audio hosts were read for what they
call on a stream's open, its errors and the default device, and each call was looked
up in ALSA's API reference, PulseAudio's module documentation and Apple's developer
documentation. `tools/platform-facts.ron` has three Linux facts (ALSA's `default` PCM
and who moves a stream when the default changes; disconnection, xrun and suspend and
their recovery; the fixed buffer) and two macOS facts (the default output unit and its
listener; the processor overload and the render callback), each with its pages and
guards, and CPAL's `unread` is gone. `cargo xtask check-layers` passes.

The guard written for a behavior that had none: the errors a stream plays on through
(an xrun, `DeviceChanged`, `RealtimeDenied`) were a `matches!` inside the output's
error callback, tested nowhere. They are now `rules::plays_on`, held by
`a_glitch_or_a_reroute_plays_on`: ALSA recovers an xrun under the stream (CPAL calls
`snd_pcm_prepare` after `-EPIPE`), and Core Audio's default output unit reports a
move it goes on through.

**What the pages contradicted.** `rules.rs` said Core Audio's default "is an endpoint
already". It isn't in CPAL 0.18.2: the default device's stream is built on Core Audio's
default output unit (`kAudioUnitSubType_DefaultOutput`), which Apple describes as
sending to the user-designated default output, and CPAL reports `DeviceChanged` when
the default moves. The backend's behavior holds either way: Apple's pages don't say
whether a stream already playing follows, and on 3360's runner the sound came back
only once the watch built the stream again (337 to 511 ms after the move, one rebuild
in each of 20 runs), which the `device-loss` cell for `macos-in-house` requires. The
comment is fixed; nothing a player hears changes.

**Deviations.**
- Apple's current symbol pages (`kAudioUnitSubType_DefaultOutput`,
  `kAudioHardwarePropertyDefaultOutputDevice` and the rest) carry the declaration and
  no description, even rendered in a browser. The default output unit's description
  is cited from Apple's archived *Core Audio Overview* (System-Supplied Audio Units);
  the symbol pages are cited for the names.
- ALSA's current reference gives `snd_pcm_hw_params_set_period_size_near` and
  `snd_pcm_hw_params_set_buffer_size_near` no entry; the buffer fact cites the PCM
  interface page and the hardware-parameters group, and says so.

Docs: the facts are in `tools/platform-facts.ron` and the output's module docs, where
`docs/platform-backends.md` (ADR-0202's rule) sends a reader; no other page names a
system's sound behavior.

Book: none, no public API changed: the facts and the rule are inside
`shuyi-sound-out` and `tools/`.

Skills: none, no schema, template, format or problem code changed.

Coordinated: 3906 (told of the files; no overlap).

Follow-ups: none
