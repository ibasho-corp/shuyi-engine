---
id: "3087"
title: "Headphones unplugged on Windows: the in-house sound's listening check"
type: feature
milestone: "Engine: in-house platform"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["3031"]
nick_input: sign-off
completed: 2026-12-04
---

# 3087 — Headphones unplugged on Windows: the in-house sound's listening check

## Context

3031 put the in-house sound behind `shuyi-app`'s `in-house-sound` feature, and one of
its criteria is a player's: "Unplugging headphones on Windows keeps sound going on the
speakers within a second." CI's `device-loss` cell holds the backend to it on a virtual
endpoint, taken away and given back while it plays (heard again 15 to 31 ms after the
endpoint is back), and Nick listened to the game with the new sound on Windows and in
the browser and signed it off. He had no headphones at hand, so that one check moved
here, apart from the work that goes on (his words, 2026-11-02: "we can do that in a
decoupled followup").

What it adds that CI can't: a real device going away while another stays, where CPAL's
stream may follow the new default itself or be lost and rebuilt
(`crates/sound-out/src/windows.rs`, [ADR-0075](../../docs/adr/0075-in-house-sound-output-cpal-beside-quad-snd-a-worklet-fed-by-messages-and-a-virtual-endpoint-for-windows-evidence.md)).

## Nick input

**Sign-off:** with headphones plugged into the Windows machine, play the game built with
the new sound, unplug them while music plays, and say whether the music carries on
from the speakers within about a second, and whether plugging them back moves it there
again.

## Scope

**In:**
- A build of the game with `in-house-sound` on, at the engine's revision of the time,
  as 3031's completion notes say (since 3032, the root `[patch.crates-io]` of
  `quad-alsa-sys` from `tools/sound-parity/quad-alsa-sys-held`, the
  feature on `shuyi-app`, the game started from its own folder so it finds `music\`).
- Nick's check, and his words in the completion notes.
- If it fails: what the output's own counts say (`Output::stats`: rebuilds and silent
  callbacks), and a ticket for the fix.

**Out (do not do):**
- Changing the default backend (3084).
- A device picker or exclusive mode (3031's **Out**).

## Implementation steps

1. Build the game as **In** says, and give Nick the commands, in PowerShell.
2. Record what he says.

## Acceptance criteria

- [x] Nick unplugged headphones while the game played with the new sound, and says
      whether it went on from the speakers within a second.
- [x] His words are in the completion notes.

## Tests required

- Manual: the sign-off.

## Completion notes

**The check failed.** The output follows the device, but the game's sound doesn't come
back. 3365 is the fix.

**What was done**

- The game was built in a scratch worktree of the game repository, never committed:
  `shuyi-app`'s line in the game's root `Cargo.toml` given `features =
  ["in-house-sound"]`, and a root `[patch.crates-io]` of `quad-alsa-sys` from the
  engine at the game's pin (`git = "https://github.com/ibasho-corp/shuyi-engine", rev =
  "<the pin>"`), built `cargo build --release -p trpg-app --features private-assets`
  with `assets-private/` checked out at the game's `assets-private.rev`, and started
  from its own folder (`& ".\target\release\visions-of-shuyi.exe"`) so it finds
  `music\`. `cargo tree -i cpal` showed `shuyi-sound-out` in it.
- First at the game's pin then, `81ff016f` (game main `8ba7b689`): the game didn't
  build against the engine's main, whose API had moved. Then at its next pin,
  `0839c3e5` (game main `1d1564e4`), which holds 3350.
- When both failed, the engine's sound probe on the same machine, to read the output's
  own counts while Nick unplugged. Built at `0839c3e5`:
  `cargo build -p shuyi-app --example sound_probe --features "sound-probe in-house-sound" --release`,
  run in a folder holding `corpus/` (`cargo xtask sound-parity corpus --out <dir>`),
  a copy of `tools/sound-parity/scenarios.ron` with two scenarios added (40 seconds of
  `Start(1, "tone_loop", 0.2)`, and 40 seconds of `Music("music_a", 0.2)` after
  `Load("music_a")`) and `probe.txt` naming one; `& ".\sound_probe.exe" 2> probe-log.txt`.
  Unplugged at about 10 s, plugged back at about 25 s.

**Nick's words** (2026-12-04, Windows 11, Realtek audio, headphones and speakers):

- The game at `81ff016f`, the private art in:

  > no, after unplugging no sound from system speakers, and after replugging, no sound from headphones

- The game at `0839c3e5`: "No, still silent".
- The probe, a looped effect: "finished it all worked on the probe". Its `output`
  line: `rebuilds` 2, `errors` 2, `stalls` 0, `silent_callbacks` 0, rebuilt because
  "The stream configuration is no longer valid and must be rebuilt", last on Headphones.
- The probe, streamed music: "heard from speaker after unplugging but did not hear from
  headphone after replugging". Its `output` line: `rebuilds` 5, `errors` 2, `stalls` 0,
  `silent_callbacks` 0, rebuilt because "no stream", last on Headphones with its
  callbacks running; its `streams` line: `music_a.ogg` `stalled` 11,853, `lowest` 0.

What that says: CPAL's stream is lost on the move and the output rebuilds it on the
new default, both ways, as `crates/sound-out/src/system.rs` means to. What goes quiet is
above it, in the streamed music (a feed that ran empty and was never heard again), and
in the game something more, since it went quiet at the unplug too. 3365 has the
numbers, the suspects and the guard.

**Deviations**

- The game was built twice, at two pins (above), and the probe was run, which
  **In**'s "If it fails" asked for in substance (`Output::stats`, through the probe's
  `output` line, which prints them with the rest).
- 3084, the new default, now waits for 3365 too (`blocked_by`), and the roadmap's sound
  line names it.

Follow-ups: 3365
Game: nothing to adopt, a listening check; the game turns `in-house-sound` on when
3084 makes it the default.
Book: none, no code changed.
Skills: none, no code changed.
