# The sound parity gates

What must hold before and during the move off quad-snd (ticket 2573,
[ADR-0066](../../docs/adr/0066-sound-uses-library-codecs-and-output-with-an-owned-mixer-and-parity-gates.md),
[ADR-0067](../../docs/adr/0067-sound-parity-is-judged-from-a-real-sink-against-expected-signals.md)).
CI's `sound-parity` job runs all of it on a pull request or a push that changes
a sound path (`sound` in `.github/workflows/changes.yml`).

| File | What it is |
| ---- | ---------- |
| `scenarios.ron` | What is played, and the expected signals a recording must match |
| `corpus.ron`, `corpus/` | The hashes that pin the test signals, how the Ogg files were made, and those files |
| `budget.ron` | The fixed tolerances, the performance limits and each platform's evidence contract, with how each number was measured |
| `capture.py` | Records the real output and the paired timings |
| `wasapi.py` | Windows' recorder: WASAPI loopback, through the documented COM interfaces |
| `install-endpoint.ps1` | CI's real render endpoint on a Windows runner, which has none: Scream, pinned by its hash, in its IVSHMEM mode |
| `loopback/`, `install-loopback.sh` | Shuyi Loopback, CI's device on a macOS runner whose input is what its output played: an Audio Server plug-in of our own, built and installed in the job ([ADR-0179](../../docs/adr/0179-macos-sound-evidence-a-loopback-device-of-our-own-on-the-runner.md)) |
| `mac-record.m` | macOS's recorder: a device's input, through the documented Core Audio interfaces |
| `loopback_test.py` | A known signal through the loopback, compared sample for sample, before macOS records anything |
| `alsa-sys-held/` | Holds `alsa-sys`'s place, so that CPAL and quad-snd resolve in one build ([ADR-0075](../../docs/adr/0075-in-house-sound-output-cpal-beside-quad-snd-a-worklet-fed-by-messages-and-a-virtual-endpoint-for-windows-evidence.md)) |
| `ring_test.js` | The web sound plugin under node: its ring's indices, nothing lost as the context starts, and the start's lead over a busy page |
| `retry.py`, `retry_test.py` | Which inconclusive platforms CI's gate measures again, and its test |
| `capture_test.py` | Which recordings `capture.py` makes again: one the loopback lost frames from, or a scenario quad-snd underran in |
| `crates/app/examples/sound_probe.rs` | The probe: the shared player on the real backend |
| `crates/xtask/src/sound_parity*` | The corpus's numbers, the comparator, the mixer's expected samples and the gate |

## Run it

On Linux, with `pulseaudio pulseaudio-utils libasound2-plugins libpulse0
vorbis-tools`, and the web checker's Playwright for the browser half
(`crates/cli/web/README.md`, *Checked in CI*). It needs no sound card and
touches no other sound: PulseAudio runs in a temporary home, with one null
sink.

```bash
cargo xtask sound-parity corpus --out target/sound-parity --oracle
```

```bash
cargo build -p shuyi-app --example sound_probe --no-default-features --features sound-probe --release --locked
```

```bash
python3 tools/sound-parity/capture.py native --dir target/sound-parity --probe target/release/examples/sound_probe --revision "$(git rev-parse HEAD)"
```

With `--new-probe`, a probe built with `--features sound-probe,in-house-sound` too, it
records the in-house backend beside quad-snd as `linux-in-house` (ticket 3032), and
with `--take-device` has the server end that one's stream while it plays
(its `kill-sink-input`, sent through its command-line protocol on a socket of the
scenario's, as `pactl` has no such command), as it ends a stream whose card is gone, for the
`device-loss` cell: the backend must see the loss and build its stream again, and the
time is from the loss to the sound after the gap, on a recording of the sink that ran
before it (`clock: "recording"`, `lead_ms`). Not a sink taken away: PulseAudio moves a
stream to another sink itself, so the backend sees nothing, and a sink made anew gives
its monitor nothing for about 2 seconds, so a recording started then can't see the
time. The gate fails a report without that lead, or whose backend didn't build its
stream again (`output.rebuilds`). Windows' times are the wall clock's from when its
endpoint is back (`clock: "wall"`). The in-house probe plays its scenarios and timings
without `PULSE_LATENCY_MSEC`, which quad-snd needs here and a player's system doesn't
set, and mixes at the sink's 44,100 Hz (`SHUYI_SOUND_PROBE_RATE`), as the plugin says
48,000 Hz whatever the sink runs at. The `pulse-latency` cell plays `onset` under the
variable at 20, 30, 60 and 100 ms, as players set it by hand against crackling under
Wine and Proton (ticket 3350): through ALSA's PulseAudio plugin a stream whose blocks are
as long as that latency calls back once and is never heard, so the output asks for half
of it, and gives up a device whose every stream stops before it played. Each value must
be heard for 800 ms of the scenario's sound (`pulse-latency.jsonl`), or the output must
say why not (`silent_because`): silent with nothing said fails. CI copies each build aside first, as both are
`target/release/examples/sound_probe`.

A scenario quad-snd's own output underran in is never judged either: ALSA ran dry,
so the sink got a hole, not the sound. quad-snd prints `Underrun occured` (its
spelling) on its stdout when it does, and `capture.py` plays that scenario again, up
to three times, and fails the step if each underruns (ticket 2048), as on Windows
below. A timing isn't played again: the gaps it records are its `underruns` count.
The in-house output says the same in its `output` line's `xruns`, each time the
system said its device's I/O ran late, and a scenario it says one in is played again
too, on every system (ticket 3360). A timing with a gap keeps its recording beside
the last of its side, as `perf-<side>-<pair>-gap.pcm`, to find whose the gap is.

```bash
cargo xtask sound-parity gate --dir target/sound-parity --revision "$(git rev-parse HEAD)"
```

`shuyi-sound`'s adapters need neither capture: this holds them to the corpus and
the oracle the first command wrote. The gate runs the same cells.

```bash
cargo xtask sound-parity decoders --dir target/sound-parity
```

The mixer needs neither capture nor oracle: this holds it to expected samples
worked out from the corpus's numbers. The gate runs the same cells.

```bash
cargo xtask sound-parity mixer
```

The browser half builds the same example for `wasm32-unknown-unknown`, puts it
beside the loader as CI's job does, and runs `capture.py browser --page <its
folder>`. The gate writes `target/sound-parity/matrix.json` and exits non-zero
unless every mandatory cell passed. On a machine with one platform's capture
it fails on the others': only CI, with all of them, can pass.

The Windows half is CI's `sound-parity-windows` job, and the macOS half its
`sound-parity-macos` (below), whose recordings go to this one to be judged. All three
live in `.github/workflows/sound-parity.yml`, which `ci.yml` calls, so GitHub names
them `sound-parity / sound-parity`, `sound-parity / sound-parity-windows` and
`sound-parity / sound-parity-macos`; `calibrate.yml` runs them N times on one commit
(the `run-gates` skill). On a person's machine it refuses to record unless the default endpoint
already runs at 44,100 Hz, and it would play the test signals out loud: nothing makes
that needed. A recording the loopback lost frames from is never judged, so `capture.py` plays that scenario or timing
again, up to three times (on macOS, below, longer), and fails the step if each loses
frames (ticket 2047).
Each refusal is a warning in the job's log, with how many frames went, where, and
how long the reader hadn't looked: as long as the half-second buffer, the recorder
was late; much less, the system dropped them.

Each run of packets the loopback flags silent is a line in the log too (ticket
2049). A run of exact zeros in the sound of quad-snd's native `loop`, at a join, is
quad-snd's own: on Windows it is none, 127 or 441 frames, as its mixing blocks fall.
So it is never refused, and the scenario marks its joins as `Boundary`s.

The in-house output counts the callbacks that found the device's buffer empty, as
`dry_callbacks` in each run's `output` line and in each timing's metrics (ticket
3089). A gap is then said with whose it is: `perf:underruns` and `old-new:underruns`
add that the output's buffer ran dry so many times, or that it never did, so the gap
isn't the output's. A gap the output made delays what follows by its own length,
and nothing of the sound is lost; one the loopback made loses the sound instead.
Beside a gap they name what else the output counted (ticket 3363): callbacks silent
for the mix's lock (`silent_callbacks`, which make the gap the output's), the
device's overloads (`xruns`) and its slowest callback (`took_most_ms`), each in a
timing's metrics too.

How near the output came to a gap, and why, is in the same line (ticket 3999):
`gap_most_ms`, the longest from one callback beginning to the next, and
`took_most_ms`, the longest one ran (CPAL gives the system a callback's samples
only once it returns, so the buffer drains through both). On Windows,
`margin_least_ms` is the least sound the device's buffer still held as a callback
came, 0 for a dry one, with `margin_gap_ms` and `margin_took_ms`, the gap before
that callback and how long the one before it ran: a long gap after a short run is
the thread coming late, a long run the mix. Elsewhere the three are `null`.

The same line's `kept` counts the commands the mixer's queue refused, full while no
callback drained it, and that the backend kept to send once it had room, and
`kept_most` the most kept at once (ticket 3371). A stop, a pause, a resume or a
volume change is never lost to a device that wakes late, only late: a run whose
`kept` isn't 0 sent commands faster than the callbacks took them.

The in-house feeder counts each track too (ticket 3320), in each run's `streams`
line: `{"track", "stalled", "lowest"}` for each music or voice track since the probe
last asked, and whether the `sound-feed` thread was raised. A **stalled frame** is
one a mix had nothing of a track to play: the worker that decodes it into its ring
came round too late, and the track stopped where it was while the effects played on.
It is delayed, not skipped, so it is late against the music clock for the rest of
its play, and every frame of a scenario after it differs. A track's **margin**
(`lowest`) is the fewest frames its ring still held each time the worker came round,
after the first fill: how close the mix came to catching it up, the measured worst
wait that sizes the ring (`FEED_FRAMES`, 4,096 frames: Linux's worker kept at least
3,328 of them, and macOS's, raised, 3,072). A timing's metrics take the
sum of the stalls as `stalled_frames` and the fewest of the margins as
`lowest_margin`, and keep the tracks beside them, as `streams`.

A stall is heard as a gap is, but the other sounds playing on hide it from the
recording. So `perf:underruns` and `old-new:underruns` fail on a stalled frame as
on a gap, and their detail says whose each is: the output's (its buffer ran dry so
many times), the feeder's (which track stalled, and by how many frames), or, where
neither count rose, neither's: the loopback, or what the mix was given. A failed
scenario's message names the tracks that stalled in that run.

**Re-running a failed Windows or macOS cell.** The gate judges what
`sound-parity-windows` and `sound-parity-macos` recorded, and GitHub's "Re-run failed
jobs" re-runs `sound-parity` alone, with the passed recording job and its artifact
carried over: the same recording fails again on every attempt. To record anew, re-run
the job that recorded it (its "Re-run job", or `gh run rerun --job <its id>`), which
runs `sound-parity` after it. A failed cell's log in `sound-parity` says so, with the
job's id. A Windows or macOS cell that `tools/flaky.ron` lists is re-run this way once
by itself (ticket 2064).

To see only the timings of a recording:

```bash
cargo xtask sound-parity perf windows --dir target/sound-parity
```

How long a play takes to reach the device's buffer, measured at no volume, so that
it can be run anywhere with nothing heard. It runs in a folder set up as the probe says.

```bash
cargo build -p shuyi-app --example sound_probe --features sound-probe,in-house-sound --release
```

`capture.py encode` remakes the Ogg files and `corpus.ron`, by hand on Linux,
never in CI. A change to the corpus's numbers fails until then.

## What is compared with what

- **The expected signals are independent.** A WAV's expected samples are the
  numbers that made it. An Ogg file's come from `oggdec`, a decoder apart from
  every backend: `corpus.ron` pins its output's hash, which is *decoded PCM
  equality*. `lossy_min_snr_db` is the different question of how far the lossy
  file may be from its source.
- **One alignment.** The marker, nonperiodic noise that differs by channel,
  places the whole recording once. Nothing is stretched per segment and no gain
  is normalized, so lateness, a wrong level, a swapped channel and a gap all
  show. The only conversion is 16-bit samples to a fraction of full scale.
  The marker must wait in the output as every later sound does: on quad-snd
  natively the probe starts a scenario's clock at least half a second after
  its loads (`OLD_SETTLE_MS`), as a marker played the moment they ended was
  heard at once on Windows, a whole buffer (93 ms) ahead of the sounds after
  it (ticket 3998).
- **Faults prove the checks.** Every run breaks real recordings in the ways
  below and requires the checks to catch each: `fault:silent`, `channel`,
  `rate`, `voice`, `loop`, `clipping` and `marker`.
- **Runs are compared with each other** (`repeat:<scenario>`), in levels over
  short windows away from where commands land. When a replacement arrives,
  it is held to the same expected signals and to old recordings the same way.
- **What today's backend does wrong is no oracle.** `future_pause`,
  `future_rate` and `future_region` hold what a replacement must do, as their
  own expected signals; on quad-snd they report `unsupported`. `future_region`
  plays `intro_loop.ogg` from a cue with no region, so its own `LOOPSTART` and
  `LOOPLENGTH` tags say where it goes round (2397): the intro once, then the
  region twice and more, with no intro after the first pass. `mute` pins
  today's fallback and holds on quad-snd alone. `stream_gapless` holds a stream's
  loop to every frame of its join, and `voices_full` holds that a sound with no voice
  free takes none.

## The decoders

The cells of platform `decoders` hold `shuyi-sound`'s adapters to the same
expected signals as the backend's recordings, so old and new are compared through
them: quad-snd exposes no decoded samples to compare directly.

- `decoder:<file>`: a WAV's samples are exactly its numbers. An Ogg file has the
  oracle's length and is within `decoded_peak` of it. Both come out the same in
  chunks that split every packet, and `intro_loop.ogg` keeps its comments.
- `decoder-refuses:<case>`: each malformed file (`corpus::malformed_wavs`, a
  damaged Ogg file) and each file over a limit gives an error.
- `decoder-speed:<wav|ogg>`, on each captured platform, from `decoders.jsonl`:
  whole decodes of `long`, old and new in one process: each decodes once untimed,
  then they take turns old, new, new, old, with new first in every other process.
  Without both, a process's first decode and the one just after the other side's
  leaned the ratio by as much as its limit's spread (ticket 2044).
  Natively old and new are the same work on the same libraries, so the ratio is a
  verdict and `decoder-slowdown` must catch an injected one. A browser decodes
  with its own code on its own threads, seen to end at a frame, so there the ratio
  is written down and isn't one.
- `decoder-share:<wav|ogg>`: how much of the sound's length decoding it takes, on
  each platform: a decoder over its `max_share` can't feed a stream with room to
  spare. This is what holds the browser.

Whether a corrupt file's panic becomes an error depends on unwinding, which
`wasm32-unknown-unknown` lacks. There a panic in a library stops the program, so
the web's consumer decides what it hands them (3031).

## The mixer

The cells of platform `mixer` render to memory, so they are exact where nothing
real-time can be. quad-snd exposes no offline mix, so nothing comes from the old
path: expected samples are worked out in `xtask`, by plain arithmetic in floats
that shares no code with the mixer, and differ by at most a rounding step.

- `mixer:<case>`: `pause`, rates and resampling, `loop`, a region through the mix
  and through a worker's decoder, `region-from-the-file`, the Ogg file round the
  region its tags name, through a worker that goes back by an exact seek, into a
  ring that wraps over and over, fed every other block: the intro and the region
  twice, each frame the whole decode's, across its pages' edges (2397),
  `two-streams` at their own gains, `gains`,
  `clamp`, `fade`, `stereo-on-mono`, and `capacity`, a play refused with what plays
  untouched.
- `mixer:memory`: the most frames decoded and not yet mixed, over a short stream and
  a long one, against `mixer_memory.max_held_frames`. A longer stream may not hold
  more.
- `mixer-fault:<fault>`: each must be caught: a silent, swapped, quiet or wrapped
  mix, a frame lost or late, and a stream decoded whole.
- `mixer-share`, on each captured platform, from `mixer.jsonl`: how much of a sound's
  length it takes to mix 32 busy voices in a release build, against `max_share`.
  With nothing old to compare with, this is what holds the speed. `mixer-slowdown`:
  the injected slowdown must show.

The mixer's own promises are its crate's tests: `render` allocates and frees nothing
(`tests/mix_alloc.rs`), the rings lose nothing between real threads
(`tests/mix_queue.rs`), and its golden table
(`tests/mix_golden.rs`, `crates/sound/tests/golden/mix.ron`) is the same natively,
without `std` and on wasm32.

## Performance

`capture.py` holds a monitor stream open for the whole session and starts nothing
until frames flow: an idle sink takes blocks of about 2 seconds, and a stream
arriving then stalls. It runs warm-ups, then at least nine interleaved pairs of the
same workload, measuring file reads and the context's start apart, then the process's
CPU over the same three seconds of playback, every thread's (the browser's whole
process tree), the output latency against the recording, gaps in the recording
while everything plays, and the peak memory, and last whole decodes. A third side injects a
slowdown. Decode is whole against whole: a new first buffer is never compared
with an old full load, and a timed sleep isn't mixer throughput, so offline
rendering needs its own budget when it arrives.

The verdict on each metric is the median of the paired ratios and their
interquartile range, each run set against the other side's run of its own `pair`: a
run with no value of the metric, a timing whose marker went unheard, leaves its pair
out of both sides (ticket 4227). Over the budget's `max_spread` it is `inconclusive`,
which fails like anything else not passed; over `max_ratio` it is `failed`.
CI's job measures an `inconclusive` platform again, up to twice, keeping every
attempt's samples: a noisy machine says nothing either way. One rule holds for
each file `--perf-only` writes again (`perf.jsonl`, and `old-new.jsonl`, or
`decoders.jsonl` and `mixer.jsonl` where there is no old probe; `capture.py`'s
`TIMINGS`, ticket 4229): its rows go to `<name>-partial.jsonl` line by line, and
only once that is whole does the earlier file move aside as
`<name>-attempt-N.jsonl`, N the first number free, and the new one take its name.
So the gate judges the last attempt, the artifact holds every attempt before it,
and a run stopped part way truncates nothing: its rows stay apart in the partial
file, which the gate never reads. The Windows and macOS jobs do this for their platforms before they upload
them, so the gate never measures those again: an `inconclusive` cell of theirs stands
there, and their samples stay (`retry.py`). A `failed` cell is never measured again, and a slowdown shows in the median
however often it is. The injected slowdown doubles each phase, and `slowdown:<metric>`
must read it above `max_ratio` and as at least 1.5: a measure that loses more of a
doubling than that is too coarse to judge its limit (ticket 2068). The cell says too
how long the slowed runs' own work took against the others': under 1, the spin
changed what the measure itself sees. quad-snd frees a deleted sound on its audio
thread, so its decodes wait before each measure until that thread has freed the last
phase's, on every side, or a spin would have done it for the slowed runs alone
(ticket 4044). In the browser a
read or a decode ends only at a frame, so the probe times 16 reads of each file and 8
whole decodes, and a frame is a few percent of each. Raise a limit only with new
calibration runs that justify it, written in `budget.ron`, never to pass.

A play's latency has two parts (ticket 3385,
[ADR-0240](../../docs/adr/0240-a-latency-cell-reads-one-plays-moment-the-outputs-path-is-held-apart.md)):
the play's wait for the callback that takes it, anywhere from none to a period of the
output as the play's moment falls, and the output's path from that callback to the
sink. A game's plays fall anywhere in the period, so it hears the path and half a
period on average. The timed workload plays the marker six times, one after another
(ticket 4227, [ADR-0241](../../docs/adr/0241-a-latency-cell-reads-the-mean-over-the-outputs-period.md)):
each at least 0.45 s after the last, so its onset comes after the last one's 0.3 s of
sound, and each at a moment drawn in its own sixth of a stretch one of quad-snd's
native blocks long (4,096 frames, 93 ms, the longest of any backend's periods), afresh
each run (`marker_moments` in the probe). The stretches begin six blocks apart, so the
six moments cover quad-snd's block evenly, whose wait follows it to 1.7 ms. `capture.py` finds each onset past the marker
before it, and a run's `latency_ms` is the mean of the six: the mean a game hears, not
one moment's luck, so a change to when the stream starts no longer moves it. A marker
unheard, or an onset outside its marker's window, from 50 ms before its step up to, not
including, 0.45 s after it (`MARKER_EARLY`, `MARKER_APART`), is an underrun.
The in-house probe natively says each play's wait (`taken_ms` on its step), and
`capture.py` writes the run's mean latency less their mean wait as `path_ms`, which a
play's moment moves by 1.8 ms at most, never a period; `own.<platform>.path_ms` holds
it on Linux, Windows and macOS. Each run's row keeps its markers (`markers`: each one's
moment, latency and wait), to see that the waits spread over the period. Read a drift
of `latency_ms` against `path_ms` and `taken_ms` before any limit moves.

On Windows, where `cpu_ms` is the process's cycles (`QueryProcessCycleTime`), the
capture also reads each of its threads' cycles at the same two moments
(`QueryThreadCycleTime`, ticket 3376), and each row of `perf.jsonl` and
`old-new.jsonl` carries them as `threads`, in millions of cycles by each thread's
name: the names Rust's threads were given (`sound-feed`, `sound-out`), CPAL's
callback thread (`cpal_wasapi_out`), `main` for the probe's own, `unnamed` for the
rest summed (the system's, quad-snd's), and `unattributed` for the process's cycles
none of the threads there at the window's end accounts for (those that ended inside
it, and what ran between the two reads). After the old-new pairs the log prints each side's median of each, with its
share of `cpu_ms`. Elsewhere `threads` says no thread was read, never a zero. The
gate reads none of it: it says where a cost is, not whether it passes.

The two backends decode music at different times (ticket 3377): quad-snd natively
decodes each track whole as it loads, on a `music-load` thread, in the settle before
the window, and the in-house backend decodes as it plays, inside it. So each
`old-new` row of quad-snd's is charged its music's decoding for the seconds the
window played: after the window the probe decodes `music_a` and `music_b` once more
through quad-snd's own loader on a `music-load` thread, reads what that thread ran
for in `cpu_ms`'s unit (its own cycles on Windows, its `schedstat` on Linux, its CPU
clock on macOS), and says it on a `decoded_ahead` line with the track's length and the
window's. `capture.py` adds to that row's `cpu_ms` each decode times the window over
the track (`charge_decoding`), keeps what the window ran as `window_cpu_ms` and each
track's charge as `charged`, and lists the charge among the threads. The in-house
side keeps its decoding in its `cpu_ms`: what a player's machine runs while the game
plays is the measure, and only what quad-snd ran before the window is added. A
backend's own pairs in `perf.jsonl` are equal work and charged nothing, nor is the
browser's `old-new`: both pages have the browser decode each track whole before the
window, quad-snd's to play it and the in-house page's to vet it.

`cargo xtask sound-parity budget --base <rev>` holds that on every pull request
that changes code (CI's `checks` job with the PR's base, `gates --fast` with
`origin/main`; ticket 3364). It needs the engine: the light xtask, `cargo
xtask-process`, refuses it, and builds `give-up` alone (ticket 3963). It reads `budget.ron` and the one where `HEAD` left `<rev>`, and names each
number the gate reads by its path (`old_new.windows-in-house.cpu_ms.max_ratio`). A
number loosens when a ceiling goes up (every `max_ratio`, `max_spread`, `max_share`,
`max_held_frames`, `device_loss_ms` and `device_move_ms`, and the correctness
tolerances but `marker_correlation`), a floor goes down (`min_slowdown`,
`marker_correlation`, a `slows: true`, a platform's mandatory cells), or it goes
away (a limit, a `pulse_latency_ms` value). Each that loosens fails unless
`version` rose and `raises` has an entry of its path, its old value as `from`, its
new one as `to` (`None` for one gone), at least two `sightings` (two CI run ids, or
two jobs of one calibration run, `"<run id>/<job index>"`) and the `ticket` that
raised it, in `tickets/`. A tightened limit, or a new platform's first limits,
needs no entry, and a base with no `budget.ron` passes. A field added to the
budget's types has to be given its direction in `sound_parity/budget.rs` before
it compiles.

Those pairs say how much a backend's speed moves, never how fast it is. A new
backend's rows also have limits of their own, `own` in the budget (ticket 3942), read
from the same `perf.jsonl`, sides `a` and `b` pooled: `own:peak_kib` and
`own:latency_ms` hold the median to `max` in the metric's own unit, and `own:cpu_ms`
holds it to `max_ratio` of the **reference workload**'s. A runner's clock moves CPU
(Windows counts its cycles), so a fixed number would move with the runner model: the
reference is a fixed integer mix (`crates/app/examples/sound_probe/reference.rs`, the
probe's `reference` mode) that no sound ticket changes, which `capture.py` runs once in
each pair between its two sides, as side `reference`, so that a slower runner slows
both. Each in-house run over its pair's reference run is a ratio, and their median is
held. An `own` cell's interquartile range over its median past `max_spread` is
`inconclusive` and measured again, as a pair's is. `xtask`'s tests pin the reference's
result, and the probe fails a run that doesn't make it: **changing the reference means
calibrating `own` again in the same PR**. Each limit is `old_new`'s rule over a 20-run
calibration on the pinned runner images: a quarter past the worst median, the spread
twice the worst.

In the browser the memory is the browser's processes' summed resident size, which no
system keeps a peak of: `capture.py` samples it every 20 ms from `playing` to `played`
and records the largest (ticket 3942), so a spike freed before playback ends still
counts.

## A new backend

`windows-in-house`, `linux-in-house`, `browser-in-house` and `macos-in-house` are `NewBackend`s in `budget.ron`. Their
recordings are held to the same expected signals, and their own timings to the same
kind of limits, every cell mandatory. Their speed is held by `own` (*Performance*
above): a new backend with no `own` row fails. While quad-snd is recorded beside one,
`old-new.jsonl` holds the same workload on the old backend and the new in turn, and
each `old-new:<metric>` is judged by the median of the paired ratios against `old_new`
in the budget; the decoders and the mixer are measured on the old platform's row,
being the same code. A platform with no `old_new` row has no old backend to divide by
(ticket 3942): it gets no `old-new` cells, and its in-house row judges `decoder-share`,
`mixer-share` and `mixer-slowdown` from its own folder's `decoders.jsonl` and
`mixer.jsonl`, with no ratio; a missing file fails them. Its gaps stay `perf:underruns`'.
To record such a row, give `capture.py` the in-house probe alone (`--new-probe` with no
`--probe`), or the in-house page alone in the browser (`--new-page` with no `--page`,
in a browser of its own): it records the in-house row's runs and timings with their
reference runs, writes `decoders.jsonl` and `mixer.jsonl` from the in-house player into
its folder, and writes no `old-new.jsonl` (ticket 3994). A run with neither probe, or
neither page, is refused. CI still passes both until quad-snd is removed. A new backend with a device to
lose has a `device-loss` cell (`device_loss_ms`), and one that plays through ALSA's
PulseAudio plugin a `pulse-latency` cell (`pulse_latency_ms`), each described above.

On Windows a `device-move` cell (`device_move_ms`, ticket 3365) holds what a player has
of headphones going in and out where there are speakers too. After the recordings and
`device-loss`, which needs one endpoint, the job installs a second
(`install-endpoint.ps1 -Endpoints 2`), and `capture.py windows --move-device` plays
`device_move` (streamed music) while it moves the default to the second endpoint and back
through `IPolicyConfig::SetDefaultEndpoint`, as the Sound panel's Set Default does. Each
endpoint is recorded for 3 seconds from when the system names it the default: the music
must be heard there within the limit, on the wall clock, and still sound in the last half
second (`kept`), as heard then silent is what 3365 was. `device-move.json` keeps the
probe's `state` line of each step beside it.

Scream runs in its IVSHMEM mode (ticket 4009), set before it installs: in its network
mode every stream of every Scream endpoint shares one work item, and with two endpoints
one stream closing frees it under the other, which stops the kernel. A runner lost so
leaves no log, only GitHub's annotation that it lost communication, as twice in the
move. With no shared-memory device each stream drops its sound before the work item,
and the loopback records the system's mix above the driver, so nothing recorded
changes. The move's step has a five-minute limit, and `capture.py` a watchdog: past
`MOVE_BOUND_S` (120 seconds, against the step's 16) it prints what it waited for and
every thread's stack, and fails. Its `::notice::` lines, at each move and the probe's
end, are what outlives a runner that dies: the runner sends them as the step runs,
and the log only at its end.

The probe prints a `state` line at each step of a scenario: the output's counts so far,
its device and why it was last built again (with why a stream didn't open), the loudest
sample the mix gave it since the step before (`mix_peak`), and the tracks playing.
Beside what a listener heard at a moment, it says whether a silence was the mix's or
below it. `unplug_effect` and `unplug_music` are 40 seconds of a looped effect and of
streamed music with a state line each half second, for a person unplugging headphones
(3365's run).

## macOS's route

A hosted macOS runner has no device that gives back what it plays: its default is the
virtual machine's output, and Apple's "Null Audio Device", which its image installs,
gives zeros on its input. A Core Audio tap records others' sound once the system lets it
(on a runner, a grant in its permission database), but low-passes what it taps, near
0.88 of the Nyquist rate at 44,100 and 48,000 Hz alike, so nothing through it is
sample-exact (ticket 3348, [ADR-0179](../../docs/adr/0179-macos-sound-evidence-a-loopback-device-of-our-own-on-the-runner.md)).
So CI's `sound-parity-macos` installs a device of our own and records its input:

```bash
xcrun clang -fobjc-arc -O2 -framework CoreAudio -framework Foundation -o mac-record tools/sound-parity/mac-record.m
bash tools/sound-parity/install-loopback.sh ./mac-record
./mac-record use "Shuyi Loopback"
python3 tools/sound-parity/loopback_test.py ./mac-record target/sound-parity
```

Shuyi Loopback has a stereo output and a stereo input, 32-bit floats at 44,100 Hz
alone, and no controls: the mix written to its output for a sample time comes back on
its input at that time, and a moment nothing played reads as exact zeros.
`install-loopback.sh` builds it, signs it ad hoc, installs it where the sound server
loads plug-ins and starts the server again; it refuses outside GitHub Actions, as it
would add a device to every program on a person's Mac. `mac-record record` writes the
input as `parec` writes a monitor, says its rate first, and says each loss: a jump in
the input's time, an overload of the device's I/O, or its ring full, which
`capture.py`'s `DeviceRecorder` refuses as on Windows. `loopback_test.py` has
`afplay`, the system's own player, play two seconds of noise that differs by channel
through it, and fails unless every frame comes back exactly.

Then it records both backends through it as `macos` and `macos-in-house` (ticket 3360),
the probe's CPU and peak memory read from outside it, as on Windows: `proc_pid_rusage`
(`RUSAGE_INFO_V4`) gives every thread's time in the machine's ticks, which
`mach_timebase_info` makes milliseconds, and the footprint's lifetime peak.

```bash
cargo xtask sound-parity corpus --out target/sound-parity
python3 tools/sound-parity/capture.py macos --set-device --dir target/sound-parity --recorder ./mac-record   --probe target/sound-parity/probe-old --new-probe target/sound-parity/probe-new   --revision "$(git rev-parse HEAD)" --take-device
```

`--set-device` makes the loopback the default output first (`mac-record use`); without
it the recorder refuses a device at another rate. The loopback can't be taken away for
`--take-device` without starting the sound server again, which would end the
recorder's stream too, so the default output moves instead, as it does when headphones
come out: the in-house probe starts on the runner's other output device, the default
moves to the loopback while it plays, and the time is from the move to the sound, on a
recording of the loopback begun before (`clock: "recording"`, `lead_ms`), with the
backend's stream built again (`output.rebuilds`).

Three things are particular to the runner (ticket 3360). Its machine is virtual and
stops now and then, for 16 to 280 ms: what was due to be played then is never
written, so the input reads exact zeros with no jump in its time, and a timing
measured across it is that much longer. So `mac-record` runs a watchdog, a thread
with a time constraint as Core Audio's are, which wakes every 5 ms and says each wake
8 ms or more late as a loss (`stopped_ms`), and the device's I/O overloads with such
a stop, in bursts: `capture.py` plays a macOS recording again six times at once, not
three, and then waits a burst out (ticket 4045, `Patience`). Two runs of calibration
run 49724715213 failed on bursts six tries didn't outlast, one of 97 s or more in which
12 of 14 recordings lost frames, both still going when the job failed. So a play still
losing frames after six tries is recorded again every 15 s plus a recording, while
under 300 s from its first try (`MAC_WINDOW_S`, three times that burst).
`write_mac_device_loss` and `loopback_test.py` keep the same patience, and a macOS
recording made outside such a retry is refused at once (`waits_bursts_out`): the
first fix missed `loopback_test.py`'s three tries, which a burst then failed.

A runner can stay bad longer than any window: run 11 of calibration run 50227763334
lost frames in 125 recordings, needed the window on six plays, and failed 53 minutes
in, in its second `--perf-only` re-run, a process whose patience began afresh (ticket
4228). So every process of the job that records the loopback (`loopback_test.py`,
`capture.py macos` and each `--perf-only` re-run) keeps what the job has spent in one
ledger in its `--dir`, `mac-patience.json`, beside the uploaded platform folders, and
a recording on no ledger is refused too. The runner is given up at once, the job
failing with `this runner keeps losing frames`, on a play past its window, on the
job's second play to lose all six quick tries (`MAC_BURSTS`), or on its 104th lossy
recording (`MAC_LOSSY`). Of the 59 other macOS jobs of that run, 4045's last and
4228's own calibration, none had more than one such play nor more than 52 lossy
recordings, and run 11 would have been given up 31 minutes in. The job gives its runner
up in a `::error title=runner given up::runner given up: …` annotation, and `cargo xtask
flaky rerun` re-runs it once on a fresh runner, with no entry in `tools/flaky.ron`
(ticket 4234), as ADR-0239 allows a pull request one macOS runner, so not a second job
in the run. To start a ledger over by hand, delete it.
(A recorder cycle of 4,096 frames overloaded less, but lost frames it never
said.) Its timings are wide, and two are too coarse there to hold: a play's file reads
took 3 to 27 ms, and the injected slowdown read as little as 1.33 on them and 1.47 on
quad-snd's WAV decode, under what the budget's rule would set. So `budget.ron` holds
no file reads on macOS, and no WAV decode of quad-snd's: the same code Linux and
Windows hold.
A client late for its own cycle has that cycle played from
the ring the system mixes clients into, a zero-time-stamp period (16,384 frames)
before: an exact copy of what sounded then, which no corpus sound makes, since none
loops in a length that divides the period. `capture.py` finds such a copy in a
scenario's or a timing's recording (`replayed`) and plays it again, as one that lost
frames. Whole cycles of 512 frames the system wrote nothing for, amid sound, are played
again the same way (`dropped`), unless the in-house output said the gap is its own
(`output_owns`): its buffer ran dry, a callback was silent for the mix's lock or ran
its whole period, or a stream stalled. Both backends had them, the in-house one with
none of those, and quad-snd's AudioQueue can say none. Core Audio also runs the
playing process's own I/O late, which the recorder, in a process of its own, never
sees (ticket 3363): exact zeros from the cycle it missed, counted from the timing's
onset, to where it took the process up again mid-cycle, 228 to 1,496 frames, the
sound after them on time or up to 728 frames late. Both backends' timings had them
(CI runs 47208743491 and 48854251082, calibration run 49738004272), the in-house
one's callbacks a hundredth of their period. A timing's recording with such a run
while everything plays, an edge on a cycle and up to 16 cycles long, is played again
the same way (`skipped`) unless the output said it is its own; a scenario's isn't
looked at, as its own silences start on cycles. And the `sound-feed` worker, at the default class, went unscheduled past its
ring's 93 ms in most timed plays while the output's thread never did, so on macOS
`raise_worker` gives it a Mach time-constraint policy of its own, at least 2 ms of
computation in each 10 ms (the runner's kernel grants 5), which needs no rights a player lacks.

## The matrix

`matrix.json` has one cell per platform and check, each `passed`, `failed`,
`inconclusive` or `unsupported`, pinned to the revision, the corpus's and
scenarios' hashes and the budget's version. A mandatory cell not `passed` fails
the gate. Evidence that is missing, silent, from another revision or from
another corpus fails: it is never a skip.

| Platform | Evidence today | Who establishes it |
| -------- | -------------- | ------------------ |
| Linux, native | Actual output on a null sink, ALSA routed to it | This gate |
| Chromium, the real loader | Actual output on the same sink, with a real click | This gate |
| Windows | Actual output on a virtual render endpoint through WASAPI loopback, on the pinned image | This gate (3031) |
| Each of those, on the new backend | The same scenarios, as `windows-in-house`, `linux-in-house` and `browser-in-house`, with `own` cells (3942) and `old-new` cells against quad-snd on that platform | This gate (3031, 3032, 3942) |
| macOS | Actual output on Shuyi Loopback, a device of our own whose input is what its output played, as `macos` and `macos-in-house`; CI also builds and tests the in-house backend on Apple silicon and checks its floor, 14.2 (`sound-macos`) | This gate (3348, 3360) |
| Playdate | Its SDK regressions, unchanged | Not part of this harness |
| GBA | Not required | Its future ticket |

Before a port's new output implementation or switch:

```bash
cargo xtask sound-parity port-ready macos --matrix target/sound-parity/matrix.json
```

It fails until that platform has passed capture evidence with no unmet cell, and
an unavailable cell can't support a parity claim. A platform's capture is added
to `capture.py` and marked `Captured` in `budget.ron`, which makes every cell
of it mandatory.

## What each stage adds

| Stage | Before it may start | What it adds here |
| ----- | -------------------- | ------------------ |
| 2210 decoders | This gate passing | Decoder PCM against the oracles, errors and limits, equal-work decode |
| 3030 mixer | 2210 | Exact mixer samples from independent signals; an offline render budget; bounded decoded PCM over short and long streams |
| 3031 Windows, web | 3030, and Windows `port-ready` | A selectable backend beside quad-snd; old against new; `future_pause`, `future_rate`, `stream_gapless` and `voices_full` |
| 3032 Linux, macOS | 3031 | `linux-in-house`, its `device-loss` and the sniper floor; macOS built, tested and its floor checked, not recorded |
| 3350 `PULSE_LATENCY_MSEC` | 3032 | `linux-in-house`'s `pulse-latency`: heard under the variable, or said why not |
| 3348, 3360 macOS | 3032 | Shuyi Loopback; `macos` and `macos-in-house`, with `device-loss` timed on a move of the default output |
| 2397 regions | 3031 | `future_region` on the in-house backends, from the file's tags; `mixer:region-from-the-file` |
| 3084 new default | 3032, 2397, 2234, 2378 | The complete matrix on both backends, then one line flipped |
| 3942 own limits | 3084 | `own` on every in-house row, its CPU over the same job's reference workload; the browser's sampled peak memory; the gate judging an in-house row with no `old_new` row |
| 3994 recording alone | 3942 | `capture.py` recording the in-house probe or page with no old one |
| 3079 removal | 3084, 3942, 3994, and the game having run on it | A fresh, complete matrix, the removal of quad-snd's half, and its revert rehearsed |

## Giving up

Nick can scrap the whole replacement in one session at any stage until quad-snd
is removed, and only he decides to
([ADR-0068](../../docs/adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md)):
the `give-up-sound-replacement` skill.

```bash
cargo xtask sound-parity give-up --apply
```

`footprint.ron` lists what the chain has added, and each of its tickets adds its
own lines in its PR. `cargo test -p xtask` fails if a file names the chain and
isn't covered, or an edit no longer matches; CI's `sound-give-up` job really gives
up and builds what is left. Other fences in the same tests fail if `shuyi-app`
loses quad-snd, or the new backend becomes the default, before the ticket that
may do so.

Reaching the end isn't owed, but stopping is his call: an agent that hits a
roadbump reports what it costs, and doesn't stop on its own judgement.

## Limits of this evidence

Null-sink recording proves what reaches the sound server, not a speaker: an
output device's own processing and listening remain the device sign-offs of
3031, 3032 and 3079. Native gaps and latency are read from the recording, since
quad-snd reports neither. A command's moment is good to a tick and a mixer
block, which `timing_ms` covers, so sample-exact claims are made only inside
one sound, from its marker. Browser CPU counts the whole browser, its software
WebGL too: a comparison across backends, not an absolute cost of sound.
