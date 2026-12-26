---
id: "3365"
title: "The in-house sound's music goes on after headphones are unplugged or plugged back on Windows"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: sign-off
completed: 2026-12-04
---

# 3365 — The in-house sound's music goes on after headphones are unplugged or plugged back on Windows

## Context

3087 was the listening check 3031 left: with headphones in a Windows machine, play the
game with `in-house-sound` on, unplug them while music plays, plug them back. It
failed. Nick, 2026-12-04, on the game at engine `0839c3e5` (game main `1d1564e4`, the
private art in): "No, still silent", silent on the speakers after unplugging and silent
on the headphones after plugging back. The same at the older pin `81ff016f`.

The engine's sound probe (`crates/app/examples/sound_probe.rs`, built at `0839c3e5`
with `sound-probe in-house-sound`) on the same machine, Realtek audio, with headphones
and speakers as two endpoints, 40 seconds each, unplugged at about 10 s and plugged back
at about 25 s:

| What played | After unplugging | After plugging back | Its `output` line |
|---|---|---|---|
| a looped effect (`Start(1, "tone_loop", 0.2)`) | heard on the speakers | heard on the headphones | `rebuilds` 2, `errors` 2, `stalls` 0, `silent_callbacks` 0, `rebuilt_because` "The stream configuration is no longer valid and must be rebuilt", the last device Headphones |
| streamed music (`Load` then `Music("music_a", 0.2)`) | heard on the speakers | **not heard** | `rebuilds` 5, `errors` 2, `stalls` 0, `silent_callbacks` 0, `rebuilt_because` "no stream", the last device Headphones, 1,768,320 frames in 3,678 callbacks; its `streams` line: `music_a.ogg` `stalled` 11,853 frames, `lowest` 0 |

So the output itself (`crates/sound-out/src/system.rs`) follows the device both ways:
it rebuilds on WASAPI's invalidation, ends on the headphones, and its callbacks run.
What goes quiet is above it. The music's feed ran empty at least once (`lowest` 0), and
after it the music was not heard again though callbacks went on. An effect, which plays
from the bank, carries on. The first suspect is the music path in
`crates/app/src/audio/in_house.rs` (`Feeding`, `Feeding::step`, which ends a feeding
when `Feeder::is_closed`) and `shuyi-sound`'s stream (`mix::stream`): whether a stream
that underruns while the output has no device, or is rebuilt (the "no stream" reopen in
between runs `Quiet`), is ended or left closed so the worker stops feeding it. In the
game it went quiet at the first unplug too, where the probe's music didn't. The game
plays more at once than the probe, and has a window. A search of the game at
`1d1564e4` (engine pin `0839c3e5`), in a checkout:
`grep -rln 'MusicCommand::\|play_music' crates/ui/src` finds music started from the
title, camp, battle, dialogue and credits screens, and camp's switches fade one track
into the next (`MusicSwitch::after_fade` in `crates/ui/src/screens/camp/music.rs`).
`grep -n 'looped: true\|ambience' assets/audio/audio.ron` finds a looped effect on the
title (`title_campfire`), the places' looped sound beds (`bed_meadow_river`, …) and an
`ambience` group. So the step that reproduces it in the game comes first, and it says
whether the looped effects went quiet there too, which the probe's didn't.

CI's `device_loss` cell (3031, [ADR-0075](../../docs/adr/0075-in-house-sound-output-cpal-beside-quad-snd-a-worklet-fed-by-messages-and-a-virtual-endpoint-for-windows-evidence.md))
takes one virtual endpoint away and gives the same one back, with a looped effect
(`noise_loop`): neither a move to another endpoint nor streamed music. That is why it
passed. 3350 (done) added the stall check, which doesn't fire here: callbacks run.

No earlier ticket fixed this: `tickets/done` has 3031 (the device watch) and 3350 (a
stalled stream), and neither covers a music stream across a rebuild.

## Nick input

**Sign-off:** with headphones plugged into the Windows machine, play the game built
with the new sound (the commands as 3087's completion notes give them), unplug them
while music plays, and say whether the music carries on from the speakers within about
a second; plug them back and say whether it moves there again.

## Scope

**In:**
- Reproduce it first, on Nick's machine or in CI: the probe's `output` and `streams`
  lines, and a line of them at each step (a `Tick` step in a scenario says the state
  now), so a run says *when* the music stopped, not only that it did.
- The fix, for the whole class: every streamed track (music and voices, each
  `Feeding`) goes on, or starts again from where it was, after the output loses its
  stream, runs without one (`Quiet`) or rebuilds on any device. An underrun is a gap,
  never an end.
- The guard: a test in `shuyi-sound` or `shuyi-app` that drives a stream through an
  underrun and an output rebuild with no device, and holds it to being heard after;
  and a CI cell on Windows that moves the default between two endpoints while streamed
  music plays (`tools/sound-parity/install-endpoint.ps1` gives one; a second, and a
  default switch through `IPolicyConfig`, which `wasapi.py` already reaches, give the move),
  held to the music being heard again within a second.
- If the game's silence at the first unplug has a second cause, it is fixed here too
  when it is the same class (a sound path that ends on a lost device), or written as
  its own ticket otherwise.

**Out (do not do):**
- Changing the default backend (3084).
- A device picker or exclusive mode (3031's **Out**).
- A fork of CPAL, or an upstream report (`AGENTS.md`, rule 12).

**Estimated size:** about 600 lines (code 150, tests 250, CI and the probe 150, docs 50).

## Implementation steps

1. Add a per-step `output` line to the probe (or to a `Tick` step), and two Windows
   scenarios like 3087's: a looped effect and streamed music, 40 seconds. Have Nick run
   them while unplugging, as 3087 did, and read when the music's feed ran empty and when
   it stopped. The commands and the staged folder (a corpus from
   `cargo xtask sound-parity corpus --out`, `scenarios.ron`, `probe.txt`) are in 3087's
   completion notes.
2. Find what ends the music: read `Feeding::step`, `Feeder::is_closed`, the mixer's
   `take_stream` and what it does with a stream that ran dry, and `Quiet::run` (how fast
   it pulls the mix while there is no stream). Write a unit test that fails the way the
   probe did, before the fix.
3. Fix it, for every streamed track.
4. Add the CI cell that moves the default endpoint while music streams, in
   `tools/sound-parity/scenarios.ron` and `capture.py`, as `device_loss` is.
5. Build the game with the fix (3087's notes) and have Nick listen again.

## Acceptance criteria

- [ ] ~~A test drives a streamed track through an underrun and a rebuild with no device and holds it to being heard after; it fails on `0839c3e5`.~~ (not done: dropped, the stream path was never the cause, so its test passes on `0839c3e5` too; the guards that fail there are the output's, in the notes)
- [x] CI's Windows cell moves the default endpoint while streamed music plays, and the music is heard again within a second.
- [x] Nick unplugs headphones while the game plays with the new sound, and says the music goes on from the speakers within a second, and back on the headphones when he plugs them in; his words are in the completion notes.
- [x] The completion notes say which operating system documentation the Windows output wasn't checked against when it was built (3031), what it says, and what works now (Nick's ask, 2026-12-04).
- [x] Every device crate a backend is built on (CPAL now, wgpu and winit when the graphics come) has its platform facts as data: for each system, what the crate calls underneath, the vendor's documentation of it, and the guard (a test, a CI cell or a sign-off) that holds each behavior the backend relies on, pinned to the crate's version that was read. A `cargo xtask` check fails a crate in the lock whose version moved from the one read, and a guard that doesn't exist; CI runs it (Nick's ask, 2026-12-04).
- [x] The rule that a backend is written from the system's own documentation, and not only its library's, says what to do where a library leaves a behavior open, in an ADR and the skill a backend ticket follows (Nick's ask, 2026-12-04).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the endpoint itself opened where the default device refused; a failed open retried after a while; the quiet output owing only the time with no stream.
- A check: `cargo xtask` over the platform facts.
- Unit: a streamed track across an underrun and an output rebuild.
- Integration: the Windows parity cell above.
- Manual: Nick's sign-off.

## Completion notes

**The silence wasn't in the music path.** The ticket's suspects (the music's
`Feeding`, the stream's underrun, a stream ended across a rebuild) were all checked
and none were the cause: a stream driven through the stall the first run logged, with
the real `music_a.ogg` resampled to 48 kHz, is heard again every time
(`a_track_run_dry_by_a_burst_of_the_mix_is_heard_again`). What went silent was the
output's next stream. On Windows, CPAL 0.18's default device is
`DEVINTERFACE_AUDIO_RENDER` activated through `ActivateAudioInterfaceAsync`. Just
after a jack goes in or out, opening it was refused for seconds with `RPC_E_CHANGED_MODE`
("Cannot change thread mode after it is set"): 450 refusals in 14 s in one run, no
callback after, and the mix running on unheard. The endpoint itself opened at once.
The race fell on either sound: in Nick's first run with the new probe the looped
effect went silent at the replug and the music didn't.

**Which documentation the Windows output wasn't checked against (Nick's ask).** 3031
built the output from CPAL's documentation, which says a stream on the default device
"may follow it or may be lost", and not which on WASAPI; ADR-0075 watched for both.
Microsoft documents what CPAL 0.18's default device is:
[Automatic stream routing](https://learn.microsoft.com/en-us/windows/win32/coreaudio/automatic-stream-routing)
(Windows 10 1607 on, through `ActivateAudioInterfaceAsync` on
`DEVINTERFACE_AUDIO_RENDER`), and
[`ActivateAudioInterfaceAsync`](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nf-mmdeviceapi-activateaudiointerfaceasync)'s
own page: called from the main UI thread "for many implementations", its completion
on an MTA worker thread, its handler agile. The routing page's test is a player's:
play on the speakers, plug headphones in, unplug them. Nobody read either page or ran
that test; CI's `device_loss` took the one endpoint away and gave the same one back.
The refusal itself is in no page (none of the four Microsoft pages read names
`RPC_E_CHANGED_MODE`): it was found by the probe's state lines, where those pages
would have sent someone to look. ADR-0021 §2 is why nobody did: it read a library we
use by its own documentation only.

**What works now (Nick's second run, 2026-12-04, the probe at `fa3411d8`):** "All
heard", over two unplug-and-replug cycles in each of `unplug_effect` and
`unplug_music`. The state lines: CPAL's default device refused at each unplug and one
replug, the endpoint itself opened each time, and at the other replugs the watch moved
the stream to the new default within a second.

**The game (Nick's sign-off, 2026-12-04):** the game at its main `4f5a779b`, built at
its engine pin `0839c3e5` with this branch's `crates/sound-out/src` and `in-house-sound`
on, the private art in; headphones unplugged and plugged back twice while the music
played: "All heard".

**What was done**

- `shuyi-sound-out` (Windows): a stream CPAL's default device refuses opens on the
  endpoint that is the default now, by its id (`or_the_endpoint`, `ENDPOINT_ITSELF`);
  endpoints are compared by id (`same_endpoint`), so a stream on an endpoint itself
  moves when the default does; a failed open is tried again after 100 ms (`Retry`), not
  at each of the quiet output's 20 ms turns; why an open failed is kept in the rebuild's
  reason. On every system the quiet output owes the mix only the time with no stream:
  it pulled 64 blocks at once at the first loss, which ran the music's ring dry
  (`lowest` 0 in 3087's run).
- The probe prints a `state` line at each step (the output's counts, the mix's loudest
  sample since the step before, the tracks fed); `unplug_effect` and `unplug_music`
  for a person unplugging, `device_move` for CI.
- CI's Windows job installs a second Scream endpoint after `device-loss`, and
  `capture.py windows --move-device` moves the default to it and back while
  `device_move` streams music (`IPolicyConfig::SetDefaultEndpoint`); the gate's
  `device-move` cell holds each move heard within `device_move_ms` (1,000 ms) and still
  sounding at the end of its recording.
- Nick's added criteria:
  [ADR-0202](../../docs/adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md)
  amends ADR-0021 §2 (a backend is read against the system's documentation of what its
  library calls; where the library leaves a behavior open, the system's decides; the
  library's source may be read to find which call it makes) and ADR-0075's watch.
  `tools/platform-facts.ron` holds CPAL's three Windows facts with their pages and
  guards, the crates reached through it, those retiring (quad-snd, 3079; macroquad,
  miniquad, 3333) and those not read yet (CPAL's Linux and macOS, 3366; gilrs, 3367).
  `cargo xtask check-layers` (CI's `layers` job) fails a device crate in the lock with
  no entry, one read at another version than locked, a fact with no page, a guard that
  isn't there, and a waiting entry whose ticket isn't open. `docs/platform-backends.md`
  has the rule and a checklist line; the `work-ticket` skill's §3 the step.

**Deviations**

- The first criterion is unticked as written: the stream test holds the stream path to
  being heard after an underrun, and it passes on `0839c3e5` too, since that path was
  never the cause. What fails on `0839c3e5` is the fix's own guards:
  `a_stream_the_default_refused_opens_on_the_endpoint_itself`,
  `a_stream_that_did_not_open_is_tried_again_after_a_while`,
  `a_quiet_output_mixes_only_the_time_with_no_stream`, and the `device-move` cell.
- CPAL 0.18's Windows source was read to find which call its default device makes,
  which ADR-0021 §2 forbade for "cpal"; ADR-0202 now allows it for a library we call.
- The game's sign-off was built in a scratch copy at the game's pin (`0839c3e5`) with
  only `crates/sound-out/src` of this branch in it, as `crates/sound-out` and
  `crates/sound` are the same at the pin and on `main`.
- Three criteria added by Nick mid-ticket (2026-12-04), done here.
- Size: about 1,470 counted lines with the notes. It would split cleanly at the
  platform facts (ADR-0202, `platform_facts.rs`, the facts file, 3366 and 3367),
  kept here because Nick added them to this ticket's criteria.

Follow-ups: 3366, 3367
Guard: `a_stream_the_default_refused_opens_on_the_endpoint_itself` and `a_stream_that_did_not_open_is_tried_again_after_a_while` (shuyi-sound-out's rules), `a_quiet_output_mixes_only_the_time_with_no_stream`, CI's `device-move` cell (the default moved between two endpoints while music streams, held to being heard within a second and still sounding), and `cargo xtask check-layers` over `tools/platform-facts.ron` (a CPAL that moves from 0.18.2 is read again)
Behaviour: shuyi-sound-out: on Windows a stream the system's default device refuses opens on the default endpoint itself, and a stream there follows the default within two of the watch's looks; a stream that didn't open is tried again after 100 ms; `Output::rebuilt_because` adds why the last open failed, and `Output::device` why the endpoint itself was used
Behaviour: shuyi-sound-out: with no device, the mix is pulled for the time without one, not the time since the output opened
Game: nothing to adopt, the in-house sound is off in the game until 3084 makes it the default; the game's next pin move takes the fix
Book: none, no public item changed and the book has no chapter on the sound output's devices
Skills: none, no schema, template, format or problem code changed
Coordinated: local_820f06d0-5161-48cb-9580-a051e9884e0e (3741) told; no overlap answered
