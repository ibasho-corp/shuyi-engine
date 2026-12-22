---
id: "3606"
title: "delve-server: delve's world on shuyi-server with sign-in, chat and its files, the operator's command, and Linux builds for x86_64 and Arm from CI"
type: feature
milestone: "Engine: examples"
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["3604", "2636", "2637"]
nick_input: none
completed:
---

# 3606 — delve-server

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's one world
  runs on an always-free server.
- Trails' server (2789) is the pattern: a `server` feature that never
  turns on `window`, a binary over `shuyi-server`, a dev config, a
  dependency-tree test, CI builds for `x86_64-unknown-linux-gnu` and
  `aarch64-unknown-linux-gnu`, and a release workflow on a tag. This
  ticket does the same for delve with `run_world` (2636), sign-in
  (2634), chat (2635) and the files (2637).
- `grep -rnw` over `tickets/open` for `delve-server`: only this set
  (3607 connects to it, 3608 measures it, 3609 hosts it).

## Nick input

None.

## Scope

**In:** in `examples/delve`.

- **Features:** `server = ["world", "dep:shuyi-server"]` with
  `shuyi-server`'s `world` feature; never `window`.
- **`impl ChatPlaces`** (2635) for delve: `near` is the characters in
  the speaker's cell or the same town place, `party` the speaker's
  party, `by_name` the character names; in the shape 2636 settled.
- **`src/bin/delve-server.rs`** (`required-features = ["server"]`):
  `--config <path>` (2616's and 2634's settings as RON), `operator …`
  (2636's client), `--version` (the `Made`). With no config, the dev
  default: `127.0.0.1:7778`, plain, `FakeProvider` (2634) as the only
  provider, `state_dir` in a temp folder.
- **`examples/delve/server.ron`**: the dev config, commented. The
  production config is 3609's.
- **A dependency-tree test**, as trails': no `macroquad`, `miniquad`,
  `shuyi-app`, `quad-snd` or `shuyi-sound-out` under `--features server`.
- **CI:** a job `delve-server` like `trails-server` (2789): the two
  Linux targets, stripped, the size in the step summary, artifacts
  `delve-server-x86_64` and `delve-server-aarch64`, run on changes under
  `crates/net`, `crates/server`, `crates/core`, `crates/rpg`,
  `crates/crawl` and `examples/delve`; joins `ci-result`. If 2789's job
  can take a matrix of examples instead, extend it rather than copy it,
  and say so in the completion notes.
- **Release workflow:** on a tag `delve-server-v*`, as trails' (2789).
- **An end-to-end test:** the server on 127.0.0.1 with `FakeProvider`,
  two scripted clients sign in, make characters, form a party, walk,
  fight, chat, one is banned through `operator`, the server is killed
  and restarted (2637), and both characters are as they were.
- **README:** "Run a server" (dev and with a config).

**Out (do not do):**
- The online client (3607), hosting (3609), measuring (3608).
- Real providers' apps and secrets (3609).

**Estimated size:** about 800 lines (code 300, tests 300, CI and docs
200).

## Implementation steps

1. Read 2789's completed work (`examples/trails`' server parts, the CI
   job, the release workflow) and 2636's `run_world`.
2. Features, `ChatPlaces`, the binary, the dev config.
3. The dependency test, the end-to-end test.
4. CI and the release workflow; README.

## Acceptance criteria

- [ ] `cargo run -p delve --no-default-features --features server --bin
      delve-server` starts on the dev config, and the end-to-end test
      passes.
- [ ] The dependency-tree test passes.
- [ ] CI builds both Linux binaries and uploads them; zizmor passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the end-to-end test; the dependency-tree test.

## Completion notes
