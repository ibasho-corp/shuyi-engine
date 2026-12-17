---
name: run-gates
description: Run the quality gates before pushing — locally `cargo xtask gates --fast` (fmt, typos, the ticket lint, the engine lint) plus `cargo clippy` and `cargo test` of the crates the diff touches; the full `cargo xtask gates` (clippy pedantic, tests, docs, cargo-deny, machete, the web build, the layers, the no-std build, the golden tables on wasm32, the skill examples, compile times and messages, links, the docs map, the pinned Rust, the website) is CI's, run locally one gate at a time only to reproduce a CI failure. Mutation testing runs in CI only. Use before every push, and whenever CI fails and you need to reproduce it.
---

# Run the local gates

## Before a push: the fast gates and the crates you touched

On Nick's machine a full `cargo xtask gates` takes about two hours; CI
runs the same gates as parallel jobs on every PR. So before a
push, run only (ticket 3544,
[ADR-0166](../../../docs/adr/0166-fast-gates-locally-the-full-gates-in-ci.md)):

```bash
cargo xtask gates --fast                                   # fmt, typos, the ticket lint, the engine lint, the skill loaders when a skill changed
cargo clippy -p <crate> --all-targets --locked -- -D warnings   # each crate the diff touches
cargo test -p <crate> --locked
```

A crate the diff touches has a changed file under its folder; add `-p`
once per crate. A diff of Markdown, tickets or skills alone
needs `--fast` only. Paste the summary block `--fast` prints into the
PR's body (the `work-ticket` skill, §6): it says the gates CI alone runs.
A passing `--fast` also trims idle worktrees, in the background, daily
([the build folders](reference/build-folders.md)).

The full `cargo xtask gates` is CI's: push, read the jobs, and reproduce
the one that fails. Run a slow gate locally, alone, with the command its
reference file gives (the table below), only:

- to reproduce a CI failure on that gate, and then only that gate;
- for a `Breaking:` line: the game at the next pin
  ([`game-pin.md`](reference/game-pin.md)), which no CI job builds;
- for a Rust bump (the `bump-rust` skill): the full run, on the GNU
  host, as CI's Windows leg builds with MSVC.

The wasm32 golden run (`determinism`) and the API check (`api`) are
CI's: read them after the push, never run them before it (ticket 3946).

Never weaken a gate to pass it, here or in CI.

## A failure your change didn't cause

A failure every session sees (`main` red, a gate broken by two merges)
gets one owner (ticket 3755). A failed gate's row in the summary, and
its `gate <name>:` lines on stderr (the pre-push hook's too), give each
failure's key and who fixes it:

- `fixing: <branch> (#<pr>); wait with cargo xtask fix wait <key>`:
  run `cargo xtask fix wait <key>` in the background and go on with your
  ticket; it returns with the next step (`git merge origin/main`, or
  claim it);
- `won't fix: <why>`: accepted, for a ticket or `tools/flaky.ron`;
  nothing to wait for;
- `nobody fixes it yet`: `cargo xtask fix claim <key> --why <text>`,
  then fix it. A `taken` answer (status 3) names the owner: wait.

Never ask the user who fixes it, and never fix what another holds. When
it says `the base fails too`, `origin/main` fails the same way: it is
not your change's. `cargo xtask fix who <key>` reads a claim, and
`cargo xtask fix key <gate> --from <file>` a failure's keys. The owner
ends it with `cargo xtask fix release <key> --landed <sha>` once the
fix is on `main`, or `--gave-up`. A claim is renewed by every `fix`
command and push of its branch; one left 2 hours with no open PR, or 24
hours whatever its PR, goes stale, and the next `claim` takes it over.
`wontfix` is for a flake already in `tools/flaky.ron` or a known failure
a ticket owns (its id in the reason), never for a failure `main` still
needs fixed. The `work-ticket` skill, §4, says whom to tell.

## Each gate's reference

Each gate names the file of `reference/` that holds its job's detail:
what it checks, how to run it alone, how to fix it. Read it when the
gate or its CI job fails (a failed gate's output ends with its path), or
when a change adds to what it checks. *Runs*: `fast` in `--fast` (`if
touched`: when its paths changed), `full` in a full run only; `cargo
xtask gates --list` gives each local rule, and why CI alone runs some. A
new gate names its file in `crates/xtask/src/gates.rs` (`.reference`),
and `cargo xtask check-context --write` writes this table.

<!-- The gates: written by cargo xtask check-context --write from crates/xtask/src/gates.rs; do not edit. -->
| Gate | CI job | Runs | Reference |
| --- | --- | --- | --- |
| fmt | lint | fast | code.md |
| typos | tickets | fast | tickets.md |
| ticket-lint | tickets | fast | tickets.md |
| engine lint | test | fast if touched | engine-lint.md |
| imports | checks | fast | code.md |
| skill loaders | tickets | fast if touched | tickets.md |
| tutorial steps | checks | fast | tutorial.md |
| lint copy | checks | fast | code.md |
| sound footprint | tickets | fast | tickets.md |
| sound budget | checks | fast | tickets.md |
| siblings | tickets | fast | tickets.md |
| no bpy | tickets | fast | tickets.md |
| lld | tickets | fast | tickets.md |
| crew pin | tickets | fast | tickets.md |
| tickets' checks | tickets | full | tickets.md |
| layers | checks | full | code.md |
| site | site | full | site.md |
| tutorial locks | tutorial | full | tutorial.md |
| clippy | clippy | full | code.md |
| docs | checks | full | code.md |
| deny | lint | full | code.md |
| machete | lint | full | code.md |
| test | test | full | code.md |
| no-std | no-std | full | code.md |
| modules | modules | full | code.md |
| wasm | wasm | full | code.md |
| templates (grid) | templates | full | templates.md |
| templates (blank) | templates | full | templates.md |
| compile-times (crates) | compile-times | full | compile-times.md |
| compile-messages | checks | full | compile-messages.md |
| skill examples | skills | full | skills.md |
| tutorial-tries | tutorial-tries | full | code.md |
| exercises | exercises | full | code.md |
| tutorial | tutorial | CI only | tutorial.md |
| determinism | determinism | CI only | determinism.md |
| trails server | trails-server | CI only | ci-fails.md |
| export | export | CI only | ci-fails.md |
| export web | export-web | CI only | ci-fails.md |
| export linux | export-linux | CI only | ci-fails.md |
| eval | eval | CI only | ci-fails.md |
| render | render | CI only | render.md |
| web-render | web-render | CI only | web-render.md |
| web-tutorial | web-tutorial | CI only | web-render.md |
| mcp-client | mcp-client | CI only | mcp-client.md |
| bench | bench | CI only | bench.md |
| crew | crew | CI only | ci-fails.md |
| coverage | coverage | CI only | coverage.md |
| zizmor | lint | CI only | ci-fails.md |
| api | api | CI only | api.md |
| docs.rs | checks | CI only | docs-rs.md |
| sound parity | sound-parity | CI only | sound-parity.md |
| sound give-up | sound-give-up | CI only | ci-fails.md |
| playtest | playtest | CI only | ci-fails.md |
| fuzz | fuzz | CI only | ci-fails.md |
| mutants | mutants | CI only | mutants.md |
| codeql | codeql | CI only | ci-fails.md |
| perspectives | perspectives | CI only | ci-fails.md |
<!-- End of the gates. -->

Beyond the gates: [`game-pin.md`](reference/game-pin.md) (the game at
the next pin, no CI job), [`snapshots.md`](reference/snapshots.md),
[`ci-fails.md`](reference/ci-fails.md) (CI fails but local passes,
flakes, `calibrate.yml`) and [`build-folders.md`](reference/build-folders.md)
(`target/`'s compression, seeding and trim).

## `cargo xtask gates`

```bash
cargo xtask gates            # the gates the diff from origin/main needs, fast to slow
cargo xtask gates --list     # what would run, and why the others don't
cargo xtask gates --fast     # the seconds-long ones: what the pre-push hook runs
cargo xtask gates --base <rev>
```

The full run mirrors CI: from the diff (committed or not) it picks the
gates with CI's own rules (`changes.yml`'s classifier, each `ci.yml`
job's filter), runs them fast to slow and stops at the first failure. A
few add a narrower local rule (ticket 3501), which `--list` gives; CI
still runs them on every code diff. It prints a summary block on stdout:
`HEAD`, a row a gate that ran or wasn't needed, with why, and the gates
CI alone runs. Paste it into the PR's body (the `work-ticket` skill, §6).
A test fails when `ci.yml` gains a job `gates.rs` doesn't name.

What holds for every game (its gates, `lint`'s findings, snapshots) is
the shipped skill [`shuyi-gates`](../../../skills/shuyi-gates/SKILL.md);
this one holds the engine's crates, CI's jobs, the game at the next pin,
and Nick's machine.

## Hooks and scanners

Git's hooks, the work-in-progress push and the command guard:
[`hooks.md`](reference/hooks.md). The scanners CI runs and where a wrong
finding is argued: [`coverage.md`](reference/coverage.md), *Scanners*.

## Environment facts

- Nick's machine uses the **GNU** Rust host toolchain
  (`x86_64-pc-windows-gnu`). **MSVC is not installed**; never add
  anything that needs it locally.
- Put MSYS2's `C:\msys64\mingw64\bin` on `PATH` before building.
- Install tools with `cargo install --locked <tool>`.
- Setting a machine up, Linux's included: [`setup.md`](reference/setup.md).
