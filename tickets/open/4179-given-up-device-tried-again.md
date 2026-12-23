---
id: "4179"
title: "A sound device given up is tried again, and a machine with no sound card isn't asked for one ten times a second"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4179 — The sound output's retries: a device given up comes back, and no card is asked for less often

## Context

From the audit of 2026-12-22 (findings src-044.1, src-044.2 and a part of
th-flaky.5). Read from the code of `shuyi-sound-out`, not reproduced. Both
faults are in when the output's thread (`run`,
`crates/sound-out/src/system.rs` line 783) tries a new stream.

**1. A device given up is silent for the rest of the session.** When three
streams in a row stop calling back before they had played (`GIVE_UP`,
`system/rules.rs` line 202), `run` keeps the device in `given_up` (line
850). From then on the only way to a new stream is a default device that
differs (line 858); `retry.due` is never reached.

- On Linux that never comes: CPAL's ALSA host always answers one device,
  `default` (cpal 0.18.2, `host/alsa/mod.rs` lines 141 and 175).
- On Windows it never comes either while the stream was on the default
  device. CPAL's default is a handle whose `id()` is worked out at each
  call (`host/wasapi/device.rs` lines 500–546). So `is_default(host,
  given_up)` compares the default now with the default now, and 3350's
  "Another default device … gets streams of its own" doesn't hold.

3350 (done) wrote this for a `PULSE_LATENCY_MSEC` that never works, which
is permanent. The code treats a passing hang the same: a sound server that
for about two seconds takes streams and doesn't call back (a laptop
waking, the server restarted) is given up in one stall and three streams
of half a second each. A server that refuses the open is not this case: it
goes through `Retry` and comes back.

**2. With no device, a stream is tried ten times a second for ever.**
`Retry::due` (`rules.rs` line 417) is true each 100 ms with no back-off,
up to 36,000 tries an hour. 3365 (done) chose 100 ms for an endpoint that
refuses for seconds after a jack moves. On a machine with no sound card (a
container, an agent's cloud machine with a window under Xvfb) it goes on
all session. On Linux each try reaches `snd_pcm_open`, and nobody sets
alsa-lib's error handler (not CPAL 0.18.2, not us), so it may print
several `ALSA lib …` lines each time into the log an agent reads. That
isn't confirmed: step 1.

**A sighting beside them.** On 2026-12-22, `main`'s run 50984386826 failed
`the_system_or_a_quiet_output_and_why` on macOS with "it never asked"
(`crates/sound-out/src/lib.rs` line 488), says the audit; read the log
before you use it. The failure says nothing of what the output was doing.

## Nick input

None.

## Scope

**In:**

- **`GivenUp`**, a pure rule in `rules.rs`, with no clock of its own: one
  stream is tried 5 s after the device was given up, then after twice as
  long each time, at most once a minute. A try whose stream plays past
  `PLAYED` clears it. One that stalls is given up again at that first
  stall, not after three more.
- **The endpoint is remembered by its id.** When a stream opens, keep
  `device.id()` as it is then (`cpal::DeviceId`); `given_up` holds that
  id, and "another default" compares it with the default's id now. It
  covers Windows.
- **`Retry` backs off:** each 100 ms for the first 5 s after a stream was
  lost or first refused, then doubling, to at most 900 ms when some stream
  has played in this session, and at most 30 s when none has. A default
  device that appears where the last look found none (Windows, macOS)
  starts it over.
- **The owner is told once**, as now (`TellOnce`). When a given-up device
  plays again, the log says so in one line.
- **`wait_for` in `lib.rs`' tests** says on its timeout what the output
  was: `device()`, `calls()`, `rebuilt_because()`, `take_problem()`.
- `tools/platform-facts.ron`'s rows and the module's doc (lines 11–15) say
  the new rules.
- **Either order with 3378:** if 3378 is done, its state machine and its
  `Retry` property gain these rules; if not, nothing to do (3378 models
  the rules as it finds them).

**Out (do not do):**

- Running the mix on the quiet clock while the first stream opens: a sound
  asked for while a device wakes must be heard from its first frame (3369,
  3370), and a mix run meanwhile would play it to nobody.
- A wake from sleep noticed as such (3386 does it). The timed try covers
  it within a minute.
- Skipping tries while the output is held: nothing holds it on a desktop
  today.

## Implementation steps

1. **Look first.** On a Linux machine or container with no card, run
   hello-grid in a window under Xvfb for 10 seconds (not with a capture
   plan, which returns before the sound opens) and count the `ALSA lib`
   lines. Write the count here. If none are printed, part 2 is only about
   wasted opens; keep it, it is a few lines.
2. `GivenUp` and `Retry` with table tests on made-up times.
3. The endpoint's id, then `run`. While a try's stream is silent the mix
   waits up to `FIRST_CALL`; the doubling bounds how often.
4. The test's message, `platform-facts.ron`, the docs.

## Acceptance criteria

- [ ] By test, on made-up times: a device that calls back again 4 s after
      it was given up plays at the next try, 5 s after; one that never
      does is tried at most once a minute from the fifth try on.
- [ ] By test: with `given_up` holding endpoint A's id, a default whose id
      is B gets streams, for a stream that was on the default device too.
- [ ] By test: `Retry` allows at most 60 tries in the first minute and 180
      in the first hour when no stream ever opened, and never waits more
      than 900 ms once one has played.
- [ ] The `device-loss` and `device-move` cells of the sound gate pass.
- [ ] The notes give the `ALSA lib` lines of step 1 before and after.
- [ ] Guard (AGENTS.md rule 14): the table tests of `GivenUp` and `Retry`,
      named in `tools/platform-facts.ron`.
- [ ] A `Behaviour:` line for shuyi-sound-out.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`rules.rs`): `GivenUp` and `Retry` as tables of time and answer.
- Unit (`system.rs`): the given-up path of the loop over the `Fake` stream
  (the choice of `why`, lines 853–871, moved into a function that takes
  the default's id).

## Completion notes

*(Filled in by the session that completes the ticket.)*
