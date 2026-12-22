---
id: "3388"
title: "verify --complete boots the native export: the built program runs a few frames with no window shown, and the ship bar fails when it doesn't start or paints nothing"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/verify/ship", "crates/cli/src/contract/export.rs", "crates/app/src"]
---

# 3388 — verify --complete boots the native export

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 15) found that Talos Engine's `export.run` boots the exported
program offscreen and returns its first frame
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

`verify --complete` (4002, done; `docs/contract.md` §verify) checks the
game against its ship bar and, for `web` (`SH2213`), only that
`export web` builds. Nothing checks that a native export starts. A
program that builds and then fails at start (a missing file in the
bundle, a panic in setup) passes every check an agent runs. CI's export
job runs Snake's export (3536); a game's own CI and its agent don't.

## Nick input

None.

## Scope

**In:**
- A start mode of the native program a game exports, read from an
  environment variable (`SHUYI_SMOKE=<frames>`), checked only in builds
  that `export` makes: it runs that many frames through the same
  platform loop, writes the last frame as PNG to a path given in
  `SHUYI_SMOKE_OUT`, and exits 0; a panic or an error exits non-zero
  with the message on stderr. The window stays hidden where the
  platform backend allows it; where it can't (step 1 says), it opens
  and closes.
- A new ship part `native` in `verify --complete`, after `web`: export
  the game for the host target into `target/shuyi/verify/native`, run
  it with `SHUYI_SMOKE=10` and a time limit of 60 seconds, and fail
  (a new code, `SH2214`) when it doesn't exit 0 in time, or when the
  frame is one colour. Its `why` holds stderr's last 20 lines.
- On a machine with no display (CI on Linux), the part is skipped with
  a limit, never failed, unless a virtual display is found (`DISPLAY`
  set).

**Out (do not do):**
- Running exports for targets other than the host's.
- Comparing the frame with anything (4067 does reference pictures).

**Estimated size:** about 900 lines (code 450, tests 300, docs 150).

## Implementation steps

1. Weigh the capture mode first (`crates/app/src/capture.rs`): it already
   runs a plan of exact frames, writes the pictures and exits 0 or not.
   It is behind the `capture` feature and never in a shipped build
   (ADR-0052 §3), so it needs an export made with that feature, as 3336
   plans one. Use it if it can serve, and drop `SHUYI_SMOKE` below. Add
   `SHUYI_SMOKE` only if it can't, and say why in the completion notes.
   Then find where the exported program starts (`crates/app`, the
   macroquad backend) and whether its window can start hidden through
   miniquad's config; record the answer in the completion notes.
2. The smoke mode, behind the env variable, compiled into export
   builds only (the flag `export` already passes, or a cargo feature it
   turns on).
3. The `native` part in `crates/cli/src/contract/verify/ship`, and
   `SH2214` with its `explain` text in the problem codes.
4. Tests: the example game's export starts and paints; a test game
   that panics in setup fails the part with its message.
5. `docs/contract.md`'s `verify` section and the problem codes table;
   the `shuyi-ship` skill.

## Acceptance criteria

- [ ] `verify --complete` on an example game on Windows passes `native`
  and leaves a PNG that isn't one colour.
- [ ] A game that panics in setup fails `native` with `SH2214` and the
  panic's message in `why`.
- [ ] With no display on Linux the part is skipped with a limit.
- [ ] A game run normally ignores nothing new: without `SHUYI_SMOKE`
  the program behaves as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the two cases above, the first marked to run only where
  a display is present.

## Completion notes
