---
id: "3351"
title: "A Linux game keeps needing ALSA's library, decided and written where a game's maker reads it"
type: feature
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3032"]
nick_input: decision
completed: 2026-12-03
---

# 3351 — A Linux game keeps needing `libasound`

## Context

3032 asked that the in-house sound keep a "planned silent launch without an audio
library", or that migration wait. What 3032 found, in CI's `sound-parity` job (the
step *What each native probe loads*) and its `sound-linux-floor` job:

- **Neither backend has it.** quad-snd's probe and the in-house one both name
  `libasound.so.2` in `DT_NEEDED`: the system's loader refuses to start either where
  that library is missing, before any of our code runs. CPAL's ALSA host links it
  through `alsa-sys`, which finds it with `pkg-config`; it opens nothing with
  `dlopen`. So making the in-house backend the default (3084) takes nothing away
  that players have today.
- **The packages say so.** [`docs/targets/desktop.md`](../../docs/targets/desktop.md)
  names ALSA among what a Linux package runs with, and `shuyi doctor` checks it.
- **The plan that assumed otherwise.** 3004's text once had 3032 open ALSA with
  `dlopen`; 3071 now says not to assume it. ADR-0136 plans winit and wgpu, which
  open their libraries with `dlopen`, so after 3333 ALSA may be the one library a
  Linux package can't start without.

[ADR-0142](../../docs/adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md)
records 3032's choice and this question.

## Nick input

**Decision:** must a Linux game start, without sound, on a system that has no ALSA
library at all (some minimal containers and servers; every desktop Linux and SteamOS
has it)? If not, the requirement stays as the packages say, and this ticket only
writes that down. If yes, the sound backend loads ALSA at run time.

## Scope

**In:**
- **The order, whichever the answer:** this ticket is the decision and what can be
  done before 3079; 3084 waits for it, 3079 waits for 3084, and the run-time load a
  "yes" asks for comes after 3079 in a ticket of its own. So no ticket here waits on
  one that waits on it.
- **If the requirement stays:** say so in `docs/targets/desktop.md` (what a package
  needs to start) and in ADR-0142's status line.
- **If it must start silent: it waits for 3079.** A build with `in-house-sound` still
  holds quad-snd (`crates/app/Cargo.toml` declares it whatever the features), whose
  ALSA bindings the root patch makes `alsa-sys`'s, so the program needs
  `libasound.so.2` at load time through quad-snd alone, whatever the in-house backend
  does. A silent start is only possible, and only provable, in a build without
  quad-snd: after 3079 removes it. So this branch writes a new ticket (the
  `write-ticket` skill), blocked by 3079, and this ticket is done with it. The new
  ticket loads `libasound.so.2` at run time and falls back to `Output::null` with the
  backend's one warning line, as a machine with no device does. Prefer a released crate or CPAL feature that does it, checked against
  ADR-0002 §8; otherwise an adapter of our own over the documented ALSA calls CPAL
  needs, written from ALSA's documentation, in `shuyi-sound-out`'s `sys`. Its
  scope holds:
  - `cargo xtask sound-parity` and CI prove that the in-house probe, built without
    quad-snd (the build after 3079, which the proof names), started with no
    `libasound.so.2` on the library path, starts and plays nothing, and the
    `linux-in-house` cells still pass;
  - 3071's library lists drop `libasound.so.2` for builds with the in-house
    backend alone, and `shuyi doctor`'s `lib-alsa` row becomes a build-only check.

**Out (do not do):**
- quad-snd's own linking, or leaving quad-snd out of an in-house build: both go
  with 3079.
- PipeWire or JACK hosts.

**Estimated size:** about 30 lines either way: the decision, the docs, and on a
"yes" the new ticket (whose own work is about 600 lines: code 300, tests and CI 200,
docs 100).

## Implementation steps

1. Ask Nick the decision (`ask-nick`).
2. Do the branch his answer picks.
3. Update ADR-0142's status and `docs/targets/desktop.md`.

## Acceptance criteria

- [x] Nick's answer is in `docs/decisions.md`.
- [x] Either the requirement is written where a game's maker reads it, or the
      ticket for loading ALSA at run time exists, blocked by 3079, with the proof
      above (a build without quad-snd, named) in its acceptance criteria.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None here. The run-time load's ticket, on a "yes": the probe started with no ALSA
  library on its path plays to the null output and says why once.

## Completion notes

Nick answered (2026-12-03): "require and notify player if they don't have".
So the requirement stays, and no run-time load of ALSA is planned.

- `docs/decisions.md`: the part *a Linux game needs ALSA's library, and
  tells the player when it's missing*, with his words and the rules.
- `docs/targets/desktop.md`: a new part, *What a Linux package needs to
  start*: `libasound.so.2` in `DT_NEEDED`, what the loader does without
  it, what to install in a container. ADR-0142's status line says the
  question is settled.
- The tickets that waited on the answer now say what holds: 3084 (the
  switch takes nothing away), 3079 (no run-time load follows it), 3071
  (keeps `libasound.so.2` in its lists, and an either-order clause with
  3361), and the roadmap's sound line.

**Deviation:** Nick's answer added a notice the ticket's two branches
didn't have. The loader refuses the program before any of the game's
code runs, so the notice can't come from the game: 3361 makes the Linux
package's `<bin>` a launcher that asks the loader what is missing and
tells the player (standard error and a dialog), for every system library
the program needs, not ALSA's alone. It is a ticket of its own, not this
one's work: about 700 lines, with an ADR and a CI proof in a container
without the library.

Follow-ups: 3361
Book: the Linux line of *Targets and export* names ALSA's library beside glibc.
