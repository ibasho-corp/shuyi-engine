---
id: "3383"
title: "A new game compiles the engine once, not once for `cargo run` and again for `cargo shuyi`"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3383 — A new game compiles the engine once, not once for `cargo run` and again for `cargo shuyi`

> **For 0.4.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). Its alias part, dropping `-q`, moved to 4906: skip it here. The rest waits for 4906's numbers.

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. On two cores it saw a build of about 2 minutes, then about 5 more for the first `check`: the second compile this ticket removes, by our reading. Its times were not repeated here.

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A new game builds the engine in two feature sets:

- `crates/cli/Cargo.toml:60-71` turns on `shuyi-core`'s `schema` and
  `bots`, `shuyi-assets`' `png` and `sfx`, `shuyi-ui`'s `schema` and
  `raster`, and `shuyi-platform`'s `harness`, `link`, `heap` and `schema`.
- The template's alias runs the tools as `run -q -p {{crate_name}}
  --example tools --features tools`
  (`templates/shuyi-default/base/.cargo/config.toml`), while its
  `README.md:8` tells a person `cargo run -p {{crate_name}}`, which builds
  without `tools`.
- Both at the template's dev opt-level 2 (`Cargo.toml.tmpl:57-58`).

So the game's bin and its tools compile core..app twice, with different
features. The finder's "157 CPU-s per variant" came from a heavily loaded
machine; the ratio (two variants for one) is the evidence, not the
seconds.

**The first `cargo shuyi` is silent.** The alias passes `-q`, so cargo
shows nothing while it compiles. The audit of 2026-12-21 saw 345 seconds
of silence on a new game's first `cargo shuyi`, with `jobs=4` on a loaded
machine. Step 1 of *Scope* sends every newcomer to that command, so it
has to speak first. The audit also counted 34 units built again, outside
crates among them, and found the tools' build about twice the bin's CPU
time, not an equal second copy.

3943 (done) made the tools reuse the test build; it did not cover the
bin. 3415 may measure `shuyi-cli` built twice, but not the engine crates'
feature variants.

**Either order with 3415:** if 3415 is done, add the clean tools build to
its compile-times report; if not, 3415 reads this ticket's numbers when
it lands.

**Either order with 4255:** if 4255 is done, take out the line in the
book's *When it's slow* (`fast-compiles.md`) that says the first `cargo
shuyi` or `cargo test` compiles the engine again; if not, 4255 doesn't
write it.

**Either order with 4210:** if 4210 is done, add the clean tools build's
`--timings` report and its compiled units to its own, as `tools: N` beside
`game: N` in `units` of `tools/compile-budget.ron`; if not, 4210 does both
when it lands.

**Either order with 4266:** if 4266 is done, a new game's tools and tests
build without `shuyi-app`: the guard counts `shuyi`, `shuyi-app`, the
backend's crates and the game's own crate as the window program's, not as
built twice, and the README names `cargo play`; if not, nothing to do
(4266 keeps this ticket's guard passing).

Amended 2026-12-22 (audit): what the window program adds and the clean
tools build's counts are settled with 4266 and 4210.

## Nick input

None.

## Scope

**In:**
- `cargo xtask tools-reuse` (`crates/xtask/src/tools_reuse.rs`) also
  builds the game's bin as `cargo run -p <game>` does, and lists the
  units compiled again (by package and features): outside crates such as
  `serde` and `syn` too, not the engine's alone.
- **First, the alias speaks.** The template's alias shows cargo's progress
  on stderr when there is something to build. Dropping `-q` is the
  simplest way: check what it adds to an agent's output when nothing is
  built. `--json`'s stdout stays clean. This line may land by itself with
  any ticket that edits the template.
- Then make the builds equal, cheapest first, measuring each:
  1. the template's `README.md` and `AGENTS.md` say `cargo shuyi run`, so
     a person builds the tools' variant;
  2. `shuyi-cli` stops changing the engine crates' features where it can:
     `harness` and `link` where they cost nothing in a release, `schema`
     derives behind a feature on by default in dev, or generated in
     `shuyi-cli`, each checked against rule 13's size toggles. Outside
     crates' features are lined up too.
- `compile-times` also times the clean tools build.
- The findings and the choice in an ADR (`write-adr`).

**Out (do not do):**
- Changing a game's release build size: any step that would grows a
  shipped game is refused (rule 13).
- Opt-levels: 3384.

## Implementation steps

1. `tools_reuse.rs`: a second build, `cargo build -p <game>`, in the same
   target; read both builds' `--message-format json` units (the existing
   `units()`), and list the engine units built twice.
2. Measure the template game's clean build of bin plus tools before any
   change (wall and CPU, `cargo build --timings`).
3. The alias, then the README/AGENTS change; measure again.
4. Each feature move of step 2 in *In*, one at a time, measuring the
   clean build and the release size of a new game.
5. The ADR; `tools/compile-budget.ron` gains the ratio below.

## Acceptance criteria

- [ ] **Guard:** `cargo xtask tools-reuse` fails when the bin build
      compiles an engine unit the tests or the tools already built (a
      test over a fixture of two unit lists).
- [ ] **Guard:** `tools/compile-budget.ron` gains a clean tools-build
      ratio, checked by `compile-times` in CI.
- [ ] In a fresh game, the first `cargo shuyi check` writes compile
      progress to stderr and nothing but its answer to stdout (a check in
      CI's `templates` job).
- [ ] The completion notes give, for each step taken, the clean build's
      wall and CPU time and a new game's release size, before and
      after.
- [ ] The ADR records which feature moves were taken and why the others
      weren't.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the twice-built detection over fixture unit lists.
- CI's `templates` job: the template builds and its tools reuse the build.

## Completion notes

*(Filled in by the session that completes the ticket.)*
