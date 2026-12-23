---
id: "2611"
title: "The hosted preview's page, its load test and accessibility review, and a month's cost to host it"
type: feature
milestone: "Engine: networking"
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2610"]
nick_input: none
completed:
---

# 2611 — The hosted preview's page, load test and cost

## Context

2602 planned a hosted preview of a turn game, as actions in and pictures
out, built and tested locally, with its cost measured for Nick to decide
on. Nick unparked it on 2026-11-23: it runs on his machine and in CI only,
and nothing is deployed or paid for until he approves the measured cost
([decisions](../../docs/decisions.md#2026-11-23-the-hosted-preview-2602-unparked-built-and-tested-locally-only)).
2602 built the worker, 2609 the server's action API and 2610 its quotas
([ADR-0141](../../docs/adr/0141-the-hosted-preview-a-worker-per-visitor-actions-in-pictures-out.md)).
This ticket is 2602's step 3, split from it for its size: the page a
visitor plays, the load test that measures it, the accessibility review,
and the estimate Nick decides from.

What 2602 measured on Hello, Grid's stage in a debug build, as a start:
35 to 75 ms an action, about 6 KB a picture at scale 1 (384 × 384).

**From 2610 (done):** the server keeps its quotas, each a flag of
`preview` with its default (`--per-address 2`, `--starts 10` a minute,
`--actions 1000`, `--rate 8` a second, `--idle 120`, `--lifetime 1800`,
`--cpu 120`, `--memory 512`, `--egress 64`), and at most 64 connections
at once. Past one it answers `429`, or `503` for every session taken, a
worker's memory or the connections, with `Retry-After` where waiting
helps: the page's message reads the `error` of each. An IPv6 address
counts as its /64. A load test from one machine is one address: it raises
`--per-address`, `--starts` and `--sessions` to run its sessions at once.
Each session that ends writes one line to the server's log: why, its
actions, its game's time in ms, the bytes it sent and the most memory
its worker held (Linux alone says it), which the load test can read
for a session's cost.

**Two of 2610's quotas are softer than their names** (a retro of PRs
#489–#680, 2026-11-28, checked at `origin/main`):
- `--memory` is checked after the fact. `Worker::resident`
  (`crates/cli/src/preview/server.rs`, lines 156–168) reads `VmRSS` from
  `/proc/<pid>/status`, and the server reads it once an action has
  answered (lines 290–297). A worker that allocates past the limit inside
  one action holds it until the action ends, and the machine's other
  workers pay meanwhile; on a system without `/proc` nothing is checked.
- `--cpu` is wall time. A session's `busy` sums `answered - began` over
  its actions (lines 545 and 259), so a worker waiting on a loaded
  machine is charged for the wait, and the help's "the game's time"
  (`crates/cli/src/preview.rs`, line 266) reads as CPU time.

The preview's HTTP reader (`crates/cli/src/preview/http.rs`, `read`) is
hand-written and conservative (`MAX_HEAD` 8 KiB, `MAX_BODY` 1 KiB, a
deadline), and only example tests cover it. A server that faces the
internet reads what anyone sends, so it gets a generated test of its
bounds before anything is deployed.

**A worker that dies says nothing of why.** Its closed pipe gives
`STOPPED` (`server.rs`, `Worker::call`), and `Live::answered` turns every
such error into a `500`. The memory `503` comes only after a good reply.
So a worker ended by a limit of its own would read as a crash, to a
visitor and in the load test's report.

**Text drawn off the grid isn't in the reply's text.** `visible_text`
(`crates/cli/src/preview/worker.rs`) keeps the snapshot's glyph rows
alone. A text run (`GlyphBuffer::add_text`) is among the overlays, so
its words never leave the worker, and `still_part` cuts its line at its
size, so new words in the same rectangle count as holding still. The
engine's menus and dialogue draw in cells, and no example or template
here draws runs (searched on 2026-12-22), so the review of Hello, Grid
below can't show it: a game with menus of text runs would give a screen
reader nothing.

Amended 2026-12-22 (audit): the server learns why a worker ended, and
the reply's text holds text runs too.

## Nick input

None. The estimate in the completion notes is for Nick to decide on later,
with the `ask-nick` skill; this ticket asks nothing.

## Scope

**In:**
- `GET /` answers one page of the server's own, its script and style in
  it or at two more fixed paths, with a strict `Content-Security-Policy`
  (`default-src 'none'`, the script and style by hash, images from `data:`
  or `blob:`, requests to its own origin only). No game program, pack,
  file, scene or state is ever on it or behind it.
- The page: the frame as an image with its `alt`, the frame's text in a
  live region (`aria-live="polite"`), a button for each action, playable
  with Tab and Enter or Space alone; one action at a time; a message when
  the session ends or a limit refuses.
- **The text holds text runs.** `Shown::text` is the glyph rows and the
  words of the frame's text runs, in order of their place, and the still
  part compares a run's words as well as its rectangle. The words come
  from the frame's buffer through a `Session` method with a default, not
  from parsing the snapshot's quoted strings. Only the words go out,
  never a run's font, rectangle or colours. A backdrop's scene stays out,
  its runs as its rows do today. This changes §3 and §4 of ADR-0141:
  amend it as the `write-adr` skill says. The test
  `the_visible_text_is_the_glyph_rows_trimmed_without_colours_or_overlays`
  pins the old rule and changes with it.
- Keys: the worker adds to each frame the player's keys for each action,
  from the game's keymap (`shuyi_ui::input::help_keys`), and the page binds
  those, translating the browser's key names to the engine's. No key is
  written into the page (`AGENTS.md` rule 8).
- A load test of concurrent sessions against a local server (an `xtask`
  command, run by a CI job on Linux): the p50 and p95 time from an action
  to its picture, each worker's CPU time and most memory, the bytes a
  session sends, and how many sessions a machine holds within the limits;
  its report kept as the job's artifact.
- An accessibility review of the fixture: a keyboard alone, and a screen
  reader (NVDA or Narrator on Windows, Orca on Linux), written in the
  completion notes.
- **The worker under an OS memory limit on Linux.** The worker sets its
  own address-space limit at its start (`RLIMIT_AS`, or `RLIMIT_DATA` if
  the fixture can't start under `RLIMIT_AS` at the default 512 MB; the
  notes say which and why), from a `--memory` the server hands
  `preview-worker`, so an allocation past it fails inside the worker and
  its session ends with the memory `503`. The call is `rustix`'s safe
  `setrlimit` (`rustix::process`; `unsafe_code` is forbidden in the
  workspace, so no `pre_exec`), a dependency of `shuyi-cli` on Linux
  only, under `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`
  (already in `Cargo.lock`; check `cargo deny` passes). The `VmRSS`
  reading stays, for the session's log line and the report. Elsewhere
  the help and the log say the limit is read after each action only.
- **`--cpu` measures CPU on Linux.** The worker's CPU time is read from
  `/proc/<pid>/stat` (`utime` + `stime`, over
  `rustix::param::clock_ticks_per_second()`), and a session's use is its
  worker's CPU time; elsewhere it stays the summed wall time of its
  actions, and the help (`preview.rs`, line 266), the log line and
  `docs/contract.md`'s or the README's row say which a system uses.
  The worker also sets `RLIMIT_CPU`'s soft limit to `--cpu` plus 10 s
  and its hard limit a few seconds higher (at the hard limit Linux sends
  `SIGKILL`, not `SIGXCPU`). It is a backstop: at the defaults
  `--deadline` (5 s) kills a stuck action first, so only a raised
  deadline or a game of several busy threads reaches it.
- **Why a worker ended.** When a reply can't come (the pipe closed, or a
  write to it failed), `Worker` takes its child's exit status before
  `stop` kills it, and answers a typed end in place of a string:
  - *CPU*, ended by `SIGXCPU`: the answer a session past `--cpu` gets;
  - *memory*, an abort whose last line on stderr is Rust's `memory
    allocation of N bytes failed`: the memory `503`, for a session's
    start as for an action. The worker's stderr is piped through the
    server and still copied to its log. A test reads the line from a real
    failed allocation, so a new Rust that words it otherwise fails it;
  - *crashed*, anything else: `500`, as today. A failed `mmap` or thread
    start under the limit can surface as a panic, and reads as this; the
    docs say so.
- **A generated test of `preview::http::read`**, a `proptest` (already a
  dev-dependency of `shuyi-cli`) in `crates/cli/src/preview/http/tests.rs`:
  over arbitrary bytes, cut into arbitrary reads by a test reader that
  counts what it gave, `read` never panics, never takes more than
  `MAX_HEAD + 4 + MAX_BODY` bytes from the stream, and answers either a
  `Request` whose body is at most `MAX_BODY` or an `Answer` of 400, 408,
  413, 431, 501 or 505 (the statuses `read` and `parse_head` give
  today);
  and with a deadline already past it answers 408 having read nothing.
  It runs in the normal `cargo test`, before anything is deployed.
  **Either order with 2528:** if 2528 is done, the reader is
  `crates/cli/src/http.rs` (`http::read`, with the preview's `Limits`
  of 8 KiB and 1 KiB in place of `MAX_HEAD` and `MAX_BODY`), and the
  test goes in `crates/cli/src/http/tests.rs`; if not, it is
  `preview/http.rs` as written here, and 2528 moves the test with the
  module.
- The load test runs with the memory and CPU limits on, and its report
  says so: the cost in the completion notes is measured under them.
- The book's chapter on targets and export, *Releasing*: what the hosted
  preview gives and what it can't, and how to run it on your machine.

**Out (do not do):**
- Deploying it, renting a machine, a domain, TLS or a hosting account.
- Video or sound streaming, matchmaking, accounts.
- A claim that what is seen can't be copied.

**Estimated size:** about 1,850 lines (code 760, tests 530, docs 310,
the CI job and its data 250).

**Split:** past 1,000 lines, split off the load test, its CI job and the
estimate into a new ticket after this one, which measures under the
worker's limits this ticket keeps.

## Implementation steps

1. The worker's limits: `preview-worker --memory`, its `setrlimit` calls
   on Linux, the CPU reading from `/proc/<pid>/stat`, the typed end in
   `Worker::call` and `Live::answered`, the help and the docs; the
   `proptest` of `http::read`.
2. The worker's frame gains each action's keys (`Shown::keys`, from the
   session's keymap) and its text the words of the text runs; `Session`
   gains what gives them.
3. The page and its paths in `crates/cli/src/preview/`, its policy, and
   the tests that it holds nothing of the game's.
4. The load test and its CI job, under the limits; its report.
5. The reviews; the book's passage; the README's and the docs' rows.
6. The completion notes: the measurements, and a month's estimate for a
   closed preview of N concurrent visitors (machine size, traffic a
   session, the price of a small VPS read on the day, with its source).

## Acceptance criteria

- [ ] A visitor plays Hello, Grid from the page in a browser without
      downloading its program or files: the browser's network log of a
      session shows the page, its fixed paths and the session's requests
      alone.
- [ ] No game Wasm, pack, source file or structured state is served at any
      path: a test asks for each kind and gets `404`.
- [ ] On Linux, a fixture worker that allocates 64 MB past
      `--memory 64` inside one action ends that session with the memory
      `503` before the action answers, and the server and the other
      sessions go on. One that allocates as much at its start gives the
      same `503`, and one that panics still gives `500`.
- [ ] On Linux, with `--deadline` raised past the CPU limit, a fixture
      action that spins gives the answer of a session past `--cpu`, not
      a `500`.
- [ ] A fixture screen drawn with text runs alone gives its words in the
      reply's text and in the page's live region, and a run whose words
      change in the same rectangle isn't still.
- [ ] On Linux, a session's `--cpu` counts its worker's CPU time: a
      fixture action that sleeps 2 s uses under 0.1 s of it, and one that
      spins 2 s uses at least 1.5 s; the help says which systems measure
      CPU and which wall time.
- [ ] The `proptest` of `http::read` runs at least 1,000 cases in
      `cargo test` and holds the bounds in the Scope.
- [ ] Unless the Split moved the load test to its new ticket (the PR
      says so, and that ticket takes these two over): the p95
      action-to-picture time, a session's CPU and memory, its bytes, and
      the sessions a machine holds are reported, measured with the
      memory and CPU limits on.
- [ ] Unless the Split moved them: the completion notes turn them into
      a plain monthly estimate of hosting a closed preview (machine size,
      traffic per session), for Nick to decide on; nothing is deployed or
      paid for.
- [ ] The keyboard and screen-reader paths are usable for the fixture, as
      the review says.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: `http::read` over arbitrary bytes and reads (the Scope's
  bounds).
- Unit: the reply's text and the still part over a frame of text runs.
- Integration: the worker's memory and CPU limits and its three ends on
  Linux (skipped elsewhere, saying so); the page's policy and what it holds; the keys a frame
  gives; every kind of game file asked for and refused.
- Load: bounded concurrent sessions, with their resources recorded,
  unless the Split moved the load test to its new ticket.
- Accessibility: the keyboard and screen-reader review of the fixture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
