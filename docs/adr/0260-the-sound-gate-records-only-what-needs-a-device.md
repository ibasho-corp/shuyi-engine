# ADR-0260: The sound gate checks with no device what gives the same answer every time, and records only what needs one

- **Status:** Accepted
- **Date:** 2026-12-24
- **Related tickets:** 4222 (this), 4261, 3079, 3908, 4202, 4271, 4702, 4708
- **Amends:** ADR-0066 (its gate's shape: which stages need a real output);
  ADR-0067 (natively a scenario is recorded only where a device is needed; the
  probe is a program, not an example; timings are seven runs held to limits
  of their own, not nine pairs); ADR-0229 §1 (`own` reads one side, seven runs) and
  §2 (the reference follows each timed run; macOS's wait for the machine); ADR-0252 §3 (`performance` goes)
- **Extends:** ADR-0236 (the sound gate's judge runs in the light build)
- **Governs:** `.github/workflows/sound-parity.yml`, `tools/sound-parity/`,
  `crates/xtask/src/sound_parity.rs`, `crates/xtask/src/sound_parity/`,
  `crates/app/examples/sound_probe.rs`, `crates/app/src/audio/in_house/tests.rs`

## Context

The gate was built to prove the in-house sound against quad-snd's. With quad-snd gone
(ADR-0252) it still took 22 to 24 minutes of runner time, after ticket 4261 had let its
recorders start together. Nick wants it under ten, with every check, speed included, on
each pull request that can change sound (`D-2026-12-22.1`).

Where the time went, in run 51453031923, in seconds:

| Recorder | Tests of its own | xtask with the engine, for the corpus | The probe | Recording | In all |
| --- | --- | --- | --- | --- | --- |
| Windows | 282 | 231 | 200 | 459 | 1,221 |
| Linux | 318 | 92 | 81 | 439 | 977 |
| macOS | 11 | 164 | 122 | 608 | 941 |
| Browser | 0 | 115 | 67 | 668 | 928 |

The judge then took 225, of which 109 built xtask again. No job found a cache: the
repository's caches are at GitHub's 10 GB, and the sound jobs run too seldom now (ticket
3908) to keep theirs. So the shape has to be fast with none.

## Decision

1. **What gives the same answer every time is checked with no device.** The decoders'
   and the mixer's cells run once, on Linux, in `sound-parity-core`, which writes them to
   `cells.json` for the judge (`cargo xtask sound-parity cells`). `sound-parity-linux-core`
   and `-windows-core` run the rest, which the judge doesn't wait for. The backend's and the
   player's own tests on the null output (`in_house`) run on Linux, Windows and macOS on
   every pull request that runs the gate. The mixer is integer code, and its cells passed
   on all three systems (run 51507195051), so one is enough. **An Ogg decode is not the
   same on each system**: its floats go through the system's `sin` and `cos`, and three
   systems gave three decodes. So each system's own tests hold its decode within the
   budget's two steps of `oggdec`'s, at every 97th sample
   (`corpus/fmt_44k_s.ogg.every97`, which `corpus --oracle` holds to `oggdec`).
2. **A device is recorded for what needs one.** Natively four scenarios stay: `silence`,
   `onset`, `wav_44k` (the path to the device changes no sample) and `crossfade` (the
   player's music clock), with latency, underruns, CPU, memory, and a device lost or
   moved. The browser runs no `in_house` test, so it keeps every scenario but `loop`,
   whose every fault `loop_gapless` fails too.
3. **Seven timed runs, three slowed, three of the decoders and of the mixer.** Each timed
   run is followed by one of the reference workload, always in that order. Medians of seven
   of a job's eighteen runs, drawn 400 times from each of 28 stored jobs a platform, passed a
   limit in one draw of 500 on macOS's CPU and never elsewhere, and nine did no better. The
   most any stored decode or mix took is under a fifth of its limit, and the least any
   slowed run showed was 1.66 against a floor of 1.5. Fewer runs also hear fewer seconds of
   music: 21 for a gap to show in, where there were 54.
4. **A build isn't compared with itself.** `perf:<metric>` set side `b` over side `a` of
   one probe: a build twice as slow is so on both sides, so no change could fail it. They
   go with their limits, and with the `slowdown:` cells of file reads and decodes, whose
   only limit was that ratio. `own` holds the speed, `slowdown:cpu_ms` proves its measure.
5. **A failed scenario is recorded once more,** in the same job, by the light judge there.
   Both recordings are kept, the matrix has an `again:<scenario>` line and the summary
   warns, so a fault that comes and goes still shows. A timing keeps ADR-0067's rule: only
   an `inconclusive` one is measured again.
6. **Nothing is built for its own sake.** The judge needs no engine, so it runs in the
   light build (`speeds.rs` holds the speed cells apart from the stages that need
   `shuyi-sound`). A recorder builds it beside its probe (`side-by-side.sh`), and
   `sound-parity-core` hands the judge job one already built. The probe is a program of
   `shuyi-app`: as an example it built the dev-dependencies too, 160 crates for 90.
7. **macOS's timings wait for its machine.** For two to three minutes after a build the
   runner is faster, the reference about three times and the timed workload twice, so
   `own:cpu_ms` read 0.46 to 0.60 of the reference's where its limit, 0.57, was set on 0.34
   to 0.46. The old gate's scenarios had filled that time unseen. So on macOS all that no
   speed is read from comes first, the slowed runs included, and the timed runs begin
   `MAC_SETTLE_S` (140 s) after the probe is built. The limit stays.
8. **The browser's two runs of the scenarios are recorded at once,** each with a sink and
   a browser of its own. The timings come after, alone.

### Each mandatory cell ticket 3079 left, and what checks it now

| Cell | Before | Now, on each pull request that runs the gate |
| --- | --- | --- |
| `decoder:*`, `decoder-refuses:*`, `mixer:*`, `mixer-fault:*` | The judge, Linux | The same cells, `sound-parity-core` |
| `capture` | Each platform | The same |
| `scenario:` and `repeat:` of `silence`, `onset`, `wav_44k`, `crossfade` | Each platform | The same |
| The same of the other scenarios, in the browser | The browser | The same, but `loop` |
| `loop`, natively and in the browser | Recorded | `loop_gapless`, which holds every frame `loop` forgave |
| `loop_gapless`, natively | Recorded | `a_looped_effect_comes_round_on_the_exact_frame`; `mixer:loop` |
| `stream_gapless`, natively | Recorded | `a_looped_track_comes_round_on_the_exact_frame`; `mixer:region-from-a-worker` |
| `future_region`, natively | Recorded | `a_tracks_region_is_heard_through_the_mix_and_a_play_once_plays_through`; `mixer:region-from-the-file` |
| `future_pause`, natively | Recorded | `a_pause_holds_where_it_is_and_a_resume_goes_on_from_there`; `the_players_pause_volume_and_rate_reach_the_mix`; `mixer:pause` |
| `future_rate`, natively | Recorded | `a_rate_goes_with_the_sounds_next_play`; the player's test; `mixer:rate-double` |
| `voices_full`, natively | Recorded | `with_every_voice_busy_a_sound_is_skipped_and_said_and_what_plays_goes_on`; `mixer:capacity` |
| `gain`, `copies`, natively | Recorded | `copies_stop_alone_and_volumes_reach_one`; the player's test; `mixer:gains` |
| `ogg_44k`, natively | Recorded | `an_ogg_effect_comes_out_as_decoded_near_another_decoders_on_every_system`; `decoder:fmt_44k_s.ogg` |
| `wav_22k`, `ogg_22k`, natively | Recorded | `a_mono_effect_at_22_khz_is_resampled_to_the_output`; `decoder:<file>`; `mixer:resample-mono-up` |
| `wav_48k`, `ogg_48k`, natively | Recorded | `decoder:<file>`; `mixer:resample-down` |
| `repeat:` of those, natively | Two recordings compared | Nothing to compare: each test expects exact samples |
| `fault:*` | Each platform | The same seven, `rate` and `clipping` on `onset`, `loop` on `wav_44k` |
| `perf:underruns`, `slowdown:cpu_ms`, `own:*`, `decoder-share:*`, `mixer-share`, `mixer-slowdown` | Each platform | The same, every limit kept |
| `device-loss`, `device-move`, `pulse-latency` | Their platforms | The same |
| `perf:<metric>`, `slowdown:` of file reads and decodes | Each platform | None: no change to the engine could fail them (§4) |

Each check that took over was seen to fail: eleven faults put in the backend, the mixer
and the Ogg decoder, one for each scenario that left, each turned at least one of its
checks red (ticket 4222's notes).

### What it costs, and how often it is wrong

Measured on CI, in seconds of a job (runs 51507195051, 51511452140, 51515425689 and
51524455229). Most of these jobs restored part of an older cache of `main`'s, and those of
"before" none. With none at all the new gate took 9.4 minutes (run 51535465324).

| Option | Before | After | Taken |
| --- | --- | --- | --- |
| Native recordings from 36 to 8, timed and slowed runs from 29 to 12 | 439 to 608 | 170 to 300 | Yes |
| The same in the browser, whose two runs of the scenarios are made at once | 668 | 290 to 333 | Yes |
| The corpus by the light xtask, beside the probe as a program | 173 to 431 | 71 to 191 | Yes |
| A judge that builds nothing | 225 | 19 to 29 | Yes |
| Tests with no recording in jobs of their own | 282 to 318 of a recorder | 0 | Yes |
| Decoders and mixer counted by callgrind (GPL, a CI tool) | about 12 of the Linux recorder | 62, and a probe's build | No |

The longest leg and the judge then make 9.3 minutes in the middle one of twenty calibration
runs, and 7.9 to 9.8 in fifteen. Five took longer: 10.1 and 10.5, on macOS machines that lost
many recordings; 11.4 twice, where the browser's timings were measured again; and 14.6, on an
Ubuntu mirror that gave its packages at 120 KB a second. macOS is the longest leg, for its
wait (§7) and the recordings its machine loses frames in and makes again (tickets 4045 and
4228).

**False reds.** `budget.ron` has each timing's rate beside `own`. Over 49 to 72 jobs a
platform (macOS's settled ones alone) no job's median passed its limit. By a log-normal
through the jobs' medians the largest rates are macOS's CPU, 1 in 500, and Linux's, 1 in 770,
and 1 − (1 − p)^n over the fifteen timings is 1 run in 280. More often, about 1 run in 7, one
is `inconclusive` and measured again in its job, which costs two to three minutes and can
take that run past ten. The 67 other mandatory cells read from a device failed in none of the
stored jobs, but for one scenario of the browser that its second recording passed (§5).

## Consequences

- A sound pull request learns its result in about nine minutes, past ten when a timing is
  measured again or macOS's machine keeps losing frames. The four native scenarios left are those no false red was ever seen on. The recordings that were judged
  wrong by chance (`future_pause`, `loop`, `loop_gapless`, `ogg_44k`) are gone natively.
- It holds more runners at once: three core jobs beside the four recorders and the judge.
  It still starts one macOS runner (ADR-0239), which runs the backend's tests too.
- An `in_house` test is now the only check of a native scenario: deleting one takes a
  cell away. The table above says which.
- macOS is the longest leg, and then the browser, until its tests run on wasm.
- A decoder or a mixer a few times slower still passes its share, as before: those limits
  are ten times the worst measured. A ticket (4723) takes up counted instructions.

## Alternatives considered

- **Counted instructions for the decoders and the mixer now:** a decode's count is steady to
  a millionth, but it takes a native probe and 62 seconds where the timings take 12. It
  would hold them tighter, not faster: ticket 4723.
- **One job that makes the corpus for all:** a recorder would wait for it, and the light
  build has to be there anyway to judge the timings.
- **A higher limit for macOS's CPU, or no wait:** 13 jobs that didn't wait read 0.46 to 0.60
  of the reference's, three over the limit, while the old gate, run beside them on `main`
  (51518123564), read 0.37 to 0.45. The machine had changed, not the sound, so the machine
  is waited for.
- **Six timed runs or five:** six put macOS's CPU past its limit in 1 draw of 130.
- **Splitting a platform's scenarios over two runners:** not needed, and a failed cell
  would no longer name one job to re-run. macOS may have one runner alone.
- **One job that builds every probe:** each recorder would wait for it (4261 took such
  waits away), and three systems can't share a build.
- **Keeping the sound jobs' caches:** the repository's 10 GB is full, and a gate that is
  fast only with a cache isn't.
- **The speed checks weekly:** Nick's no (`D-2026-12-22.1`).
