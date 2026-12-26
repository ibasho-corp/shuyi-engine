# ADR-0202: A backend is read against the system's documentation of what its library calls, its facts checked as data, and Windows' sound opens the endpoint itself when the default device refuses

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 3365 (this), 3031 (the Windows output), 3087 (the
  listening check that failed), 3366 and 3367 (the facts still to read)
- **Amends:** ADR-0021 §2 (a backend is read against the system's
  documentation of what its library calls, whose source may be read to find
  which); ADR-0075 (its device watch: on Windows the endpoint itself opens
  where the default device refuses, and endpoints are compared by id)
- **Governs:** `crates/sound-out/`, `crates/app/`,
  `tools/platform-facts.ron`, `crates/xtask/src/platform_facts.rs`

## Context

The in-house sound's Windows output (3031, ADR-0075) was written from CPAL's
documentation. CPAL's says a stream on the default device "may follow it or may be
lost", and not which on WASAPI, so ADR-0075 watched for both. On Nick's machine
(Realtek, headphones and speakers as two endpoints) the game and the sound probe
went silent when the headphones went in or out (3087).

The probe's state lines (3365) showed why. Windows ended the stream at each move,
as CPAL's default device does, and the output built another; but just after a jack
went in or out, opening a stream on that default device was refused for seconds,
450 times in 14 s in one run, with `RPC_E_CHANGED_MODE` ("Cannot change thread mode
after it is set"), while the endpoint itself opened at once. The music path above the
output was never at fault: the music and a looped effect each went silent in one run
and played through in another, as the race fell.

What CPAL 0.18's default device is, Microsoft documents: `DEVINTERFACE_AUDIO_RENDER`,
activated through `ActivateAudioInterfaceAsync`, the default as a device of its own
that Windows routes (automatic stream routing, Windows 10 1607 on). That page's own
test is a player's: play on the speakers, plug headphones in, unplug them. Nobody read
it when the backend was built, because ADR-0021 §2 reads "a library we use" like any
library: its own documentation. The refusal itself is in no page; the page that
describes what CPAL calls is where it would have been looked for, and where the test
that finds it was.

## Decision

### 1. A backend is read against the system's documentation of what its library calls

A backend built on a library (CPAL, wgpu, winit, gilrs) is read against the system's
own documentation of what the library calls there, not only the library's. Where the
library's documentation leaves a behavior open, the system's documentation decides,
and the backend is built for what it says. To know which system call a library makes,
its source may be read: we call it, we don't replace it, and nothing of it is copied.
ADR-0021 §2's rule against opening an implementation's source stays for a piece we
write in its place.

A vendor's own test of a behavior (Microsoft's unplugging, a GPU vendor's device
removal) is a guard: a CI cell where a runner can do it, or a sign-off where only a
person can.

### 2. The facts are data, and checked

`tools/platform-facts.ron` holds, for each device crate of `tools/layers.ron`'s
`devices` in `Cargo.lock`, what it calls on each system, the vendor's pages, what the
backend relies on, and the guards of each behavior. `cargo xtask check-layers` (CI's
`layers` job) fails:

- a device crate in the lock with no entry;
- a crate read at another version than locked: a library that moves is read again for
  what the new version calls, as CPAL's move to opening the default as a device of its
  own would have been;
- a fact with no `https://` page, or with a guard that isn't there (a test by its
  function's name, a sound gate's cell by its name, a sign-off by its ticket);
- what isn't read yet (`Unread`, a system in `unread`) or is being replaced
  (`Retiring`) naming a ticket that isn't open.

A crate reached only through another (`alsa` through `cpal`) points at it; one that
calls nothing of a system (a decoder) says so. The GPU backend's wgpu and winit get
their entries in the PR that locks them, which the check enforces.

### 3. Windows' sound opens the endpoint itself when the default device refuses

On Windows (`ENDPOINT_ITSELF`), a stream CPAL's default device won't open is opened on
the endpoint that is the default now, found by its id (`Host::device_by_id`). Such a
stream isn't routed by Windows, so the output's watch compares endpoints by their ids:
a default that moved off a stream's endpoint builds a stream on the new default, as it
did for other systems. A stream that didn't open is tried again 100 ms later, not at
the quiet output's every 20 ms; and the quiet output owes the mix only the time with
no stream, not the time since the output opened, which pulled a third of a second at
once at the first loss and ran a track's ring dry.

## Consequences

- The probe's state lines (`unplug_effect`, `unplug_music`) and the `device-move` cell
  (two virtual endpoints, the default moved there and back while music streams) hold
  the Windows move; the `device-loss` cell holds the loss.
- CPAL's Linux and macOS facts (3366) and gilrs' (3367) are unread, and the check says
  so until they are.
- Reading a library's source to find its calls is allowed for a library we call. A
  replacement written in its place still never opens it.

## Alternatives considered

- **Always the endpoint itself on Windows:** no refusal to fall back from, but a move
  would wait for the watch's two looks, where the default device's stream is ended by
  Windows at once. Kept as the fallback.
- **A sentence in a skill to read the system's documentation:** that is what ADR-0021
  §2 had; a version bump or a fact with no guard would pass it.
