---
id: "4266"
title: "A new game's tools and tests build without the window backend, so a headless Linux machine needs no sound or udev packages"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4906", "4752"]
nick_input: none
completed:
touches: ["templates/shuyi-default/base", "crates/cli/src/watch.rs", "crates/cli/src/export.rs", "crates/xtask/src/compile_times.rs", "crates/xtask/src/tools_reuse.rs"]
---

# 4266 — A new game's tools and tests build without the window backend

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:30] for an agent, which looks through the tools. Moved into 0.3.0.

- "the README and the book's quick start use it" becomes "the README's *In a window* uses it": 4906 put the page first.
- Step 1 takes its numbers from 4752's rows.
- Its stop rule stays: under 10 % gained on the clean tools build, close it and say so.

## Context

Found by the audit of 2026-12-22, by reading the code.

An agent's loop is headless: `cargo shuyi …`, the MCP session, `cargo
test`. None of it opens a window, and `shuyi-cli` doesn't depend on
`shuyi-app`. But the template's game takes `shuyi` with its default
features (`templates/shuyi-default/base/crates/game/Cargo.toml.tmpl:43`),
and those hold `app` (`crates/shuyi/Cargo.toml:50`). So the tool program
and every test program compile and link `shuyi-app`: macroquad, gilrs, CPAL
and, on Windows, the `windows` crate.

Two things use the backend in the template's code: `run()`
(`src/lib.rs:110`), and a packed build's `shuyi::app::pack_beside_program`
(58).

What it costs, and what isn't known:

- On Linux, `scripts/setup-linux.sh:16` says ALSA's and libudev's headers
  are needed to build. A container without them can't compile the headless
  tools.
- A clean Windows build of the game's window program is recorded at 185 s
  in CI, about 45 s of it the `windows` crate at the end (the backlog's
  numbers, not measured again here). That is the window program. Nobody
  measured what the tools' or the tests' build would save.
- `run()` compiles the engine's window loop with the game's types on each
  edit of the library, for tools that never call it.

Snake, Trails and Hello, Grid already have a `window` feature, on by
default, so CI can build them for WASI without a backend. Their own tools
and tests still build it. The template has no such feature.

**Either order with 3383:** if 3383 is done, keep its guard passing: the
window program may add only `shuyi`, `shuyi-app` and the backend's crates
to what the tools built; if not, 3383 counts those crates as the window's
own and not as built twice.

## Nick input

None.

## Scope

**In:**
- **Measure first**, on a `shuyi new --template grid` game edited by hand,
  on CI's Linux and Windows runners, three runs each: a clean tools build,
  a clean `cargo test --no-run`, and both after a one-line edit of the
  rules crate. If none of them falls by 10 % on either system, land only
  the choice for Linux below, or close the ticket and say why.
- **The template's game crate gets a `window` feature**, off by default:
  `window = ["shuyi/app", "shuyi/system-languages"]`.
  - `run()` and the bin need it (`required-features = ["window"]` on the
    bin). `link` and `packed` turn it on.
  - `default-features = false` for `shuyi` goes in the workspace's
    `Cargo.toml.tmpl`, with the kits named: a member can't turn off
    defaults that its workspace dependency keeps. Check that `shuyi add`
    still edits that line.
- **Every way to the window passes the feature.** `run --watch`
  (`crates/cli/src/watch.rs:53`), `export` and `web`
  (`Export::cargo_args`, `crates/cli/src/export.rs:648`) read the bin's
  `required-features` from `cargo metadata` and add the ones that are
  missing. So it works for any game, and one without them is built as
  today. A plain `cargo build` in `compile_times.rs` passes it too.
- **For a person**: `cargo play` in `.cargo/config.toml`, an alias of `run
  -p <game> --features window`. The README and the book's quick start use
  it. Plain `cargo run` fails with cargo's own line naming the feature.
- **The game's CI** checks the window program in a step of its own
  (`cargo clippy -p <game> --features window --all-targets`), since the
  other steps stop compiling it.
- **`doctor` and `setup-linux.sh`** say which packages are for tests and
  tools (none of ALSA, udev or X11) and which for a window.
- A `Behaviour:` line for new games. Existing games change nothing.
- **Either order with 4403** (the quick start's first change, seen under
  `run --watch`): if 4403 is done, its first command and the texts that
  name `cargo run` become `cargo play`; if not, nothing to do (4403 writes
  `cargo play`).
- **Either order with 4511** (CI runs the README's first block): if 4511 is
  done, its script swaps `cargo play` in place of `cargo run`; if not,
  nothing to do (4511 swaps the line it finds in the README).

**Out (do not do):**
- The engine's own examples.
- `shuyi`'s default features: a game that names only `shuyi` gets a window,
  as today.
- `shuyi-cli`'s own dependencies: 4265.
- One build for the window and the tools: 3383.

**Estimated size:** about 800 lines (code 250, tests 200, template 150,
docs 200).

## Implementation steps

1. The measurement, with the hand-edited game kept as a branch.
2. Tests and tools must share one feature set, or `cargo xtask tools-reuse`
   (3943) fails: the dev-dependency on the crate itself keeps `features =
   ["tools"]` alone.
3. `required_features(metadata, package, bin) -> Vec<String>` in
   `crates/cli/src/export.rs`, used by the three commands.
4. The template, its stage parts, `plans.golden`, `cargo xtask
   template-lines`.
5. The game's CI, then the engine's `templates` job with the guards below.
6. `compile_times.rs`: the reference and the `main.rs` ratio are measured on
   the window program as before, so their budgets hold.
7. The README, the book's quick start, `docs/templates.md`, `shuyi-new-game`
   and `shuyi-ship`.

## Acceptance criteria

- [ ] The notes have the four times before and after, on both systems.
- [ ] **Guard:** CI's `templates` job fails when `cargo tree -p <game>
      --example tools --features tools -e normal` or the tests' tree names
      `shuyi-app`, `macroquad`, `cpal` or `gilrs`.
- [ ] **Guard:** a job on Linux without the ALSA and udev headers runs a new
      game's `cargo test` and `cargo shuyi check`.
- [ ] `cargo xtask tools-reuse` and `compile-times --budget` pass.
- [ ] `cargo shuyi run --watch`, `cargo shuyi web` and `cargo shuyi export`
      work on a new game, and on a game made before this change (a fixture
      with no `required-features`).
- [ ] `cargo play` opens the window (by hand on Windows, in the notes).
- [ ] The game's own CI fails on a compile error in `main.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `required_features` over a fixture of `cargo metadata`: none, some
  already on by default, a bin that isn't there.
- Integration: CI's `templates` job on Linux and Windows.

## Completion notes

*(Filled in by the session that completes the ticket.)*
