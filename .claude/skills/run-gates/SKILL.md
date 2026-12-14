---
name: run-gates
description: Run the quality gates before pushing — locally `cargo xtask gates --fast` (fmt, typos, the ticket lint, the engine lint) plus `cargo clippy` and `cargo test` of the crates the diff touches; the full `cargo xtask gates` (clippy pedantic, tests, docs, cargo-deny, machete, the web build, the layers, the no-std build, the golden tables on wasm32, the skill examples, compile times and messages, links, the docs map, the pinned Rust, the website) is CI's, run locally one gate at a time only to reproduce a CI failure. Mutation testing runs in CI only. Use before every push, and whenever CI fails and you need to reproduce it.
---

# Run the local gates

Verify shared skill discovery before the other gates:

```powershell
pwsh -File scripts/sync-agent-skills.ps1 -Check
```

## Before a push: the fast gates and the crates you touched

On Nick's machine a full `cargo xtask gates` takes about two hours for one
change; CI runs the same gates as parallel jobs on every PR. So before a
push, run only (ticket 3544,
[ADR-0166](../../../docs/adr/0166-fast-gates-locally-the-full-gates-in-ci.md)):

```bash
cargo xtask gates --fast                                   # fmt, typos, the ticket lint, the engine lint
cargo clippy -p <crate> --all-targets --locked -- -D warnings   # each crate the diff touches
cargo test -p <crate> --locked
```

A crate the diff touches is one with a changed file under its folder;
add `-p` once per crate. A diff of Markdown, tickets or skills alone
needs `--fast` only. Paste the summary block `--fast` prints into the
PR's body (the `work-ticket` skill, §6): it says the gates CI alone runs.
A passing `--fast` also starts the trim of the idle worktrees in the
background, once a day (below, ticket 3545); the push doesn't wait for it.

The full `cargo xtask gates` is CI's. Run a slow gate locally, alone,
with its section's command below, only:

- to reproduce a CI failure on that gate, and then only that gate;
- where a section below says a change needs it before the push: the
  wasm32 golden run for number code, hashing, a decoder or the pack, the
  API check for a change you think breaks, and the game at the next pin
  for a `Breaking:` line;
- for a Rust bump (the `bump-rust` skill): the full run, on the GNU
  host, as CI's Windows leg builds with MSVC.

Never weaken a gate to pass it, here or in CI.

## `cargo xtask gates`

```bash
cargo xtask gates            # the gates the diff from origin/main needs, fast to slow
cargo xtask gates --list     # what would run, and why the others don't
cargo xtask gates --fast     # the seconds-long ones: what the pre-push hook runs
cargo xtask gates --base <rev>
```

The full run mirrors CI: gates fast to slow, stopping at the first
failure. It decides from the diff (committed, and anything uncommitted) which
gates apply, with CI's own rules: it reads the classifier in
`.github/workflows/changes.yml`, and each gate follows its `ci.yml` job's
filter. A few gates add a narrower local rule, said in their sections
below: the website, the tutorial's locks, and the five gates that build
whole games (the two templates, the skill examples, the tutorial's tries
and the exercises), which run only when the diff touches what a game is
built from, or the gate's own paths (ticket 3501). CI still runs those
five on every code diff. It runs them with the commands of the sections
below, stops at the first failure, and prints on stdout a summary block:
`HEAD`, a row for each gate that ran or wasn't needed (with why), and
one line after the table naming the gates CI alone runs; `--list` gives
each of those its row and its reason. Paste the block into the PR's body
(the `work-ticket` skill, §6). The table of gates is in
`crates/xtask/src/gates.rs`; a test fails when `ci.yml` gains a job it
doesn't name. The sections below stay the reference for what each gate
checks, how to run one alone, and the gates it leaves out (the
tutorial's steps, the wasm32 golden run, the API check).

The pre-push hook, `scripts/git-hooks/pre-push`, runs `cargo xtask gates
--fast` (fmt, typos, the ticket lint, the engine lint when Rust changed)
and `cargo xtask check-merges` over what each ref pushes, and refuses the
push when one fails. The post-commit hook, `scripts/git-hooks/post-commit`,
runs `cargo xtask mend-merges` after each merge commit: a merge that
changes more than resolving its parents is split into the merge alone and
a commit of its own changes, with the same files, among commits no remote
has yet (ticket 3532). If the pre-push hook refuses a merge anyway, run
`cargo xtask mend-merges` and push again; never force-push. Set them up
once per clone:

```bash
git config core.hooksPath scripts/git-hooks
```

The post-checkout hook, `scripts/git-hooks/post-checkout`, runs on
`git worktree add` (and a clone), on Windows only: it creates `target/`
and marks it compressed (`compact /c /s:target /i`), so every file a
build writes there is stored about half its size; a branch switch does
nothing, and it never fails the checkout. A full `cargo xtask gates` run
on Windows, not on CI, compresses a `target/` that lacks the attribute
first, saying so (minutes on a large folder, once); a failure there is a
warning, not a failed gate. `--fast` and `--list` skip it.

A new worktree's first build can start from a warm one: `cargo xtask
seed-target --into <worktree>`, run in the warm worktree (the
`work-ticket` skill's §2 has the commands; ticket 2078). It fills only
`target/debug/`, in the cargo layout the warm worktree was last built in
(the pinned Rust's `build/<package>/<hash>/`, or an older cargo's `deps`,
`build` and `.fingerprint`, ticket 3461): third-party output
hard-linked, the files cargo rewrites in place copied with their times,
and no fingerprint of a workspace crate, so each of those builds fresh
with its own worktree's paths. Never share a `target/` between worktrees
another way (`CARGO_TARGET_DIR`, `build-dir`, a junction): workspace
crates hash the same in every worktree, so one would test another's code.

The gates build in these target folders (ticket 2074):

| Folder | What builds there | Incremental cache |
| --- | --- | --- |
| `target/` | the workspace, and `shuyi new` for the skill examples | on: the edit loop is about twice as fast with it |
| `target/gates/games` | the `templates` gate's demo games | off |
| `target/tutorial` | the tutorial tries' renderer | off, unless `CARGO_TARGET_DIR` is set |
| `target/skill-examples-build` | the skill examples' games | off, unless `CARGO_TARGET_DIR` is set |
| `target/compile-times/timed/target` | the timed game | on, as a real game builds |

The games of the last four are made fresh each run and never edited, so
an incremental cache there only costs disk (about half of each folder).
`CARGO_INCREMENTAL` is part of each unit's hash: never set it for one
command in a folder another command writes to, or every unit builds a
second copy. A `CARGO_TARGET_DIR` from the environment is left as it is.

A passing full run, locally (not with `CI` set), ends with `cargo xtask
trim-targets` with its defaults, in one line on stderr (ticket 2076,
[ADR-0121](../../../docs/adr/0121-a-worktrees-build-output-kept-compressed-and-trimmed.md)):
in every other worktree of the repository (Claude Code's, Codex's,
any) with no build in 3 days and no cargo running, it deletes the
`incremental/` of each profile folder of `target/`, `target/gates/games`,
`target/tutorial` and `target/skill-examples*`. The next build there is
still Fresh; only its first edit is slower. It never removes a worktree,
never touches this one, and never fails the gates. A passing `--fast`
run (the pre-push hook's) starts the same trim too, at most once a day
and in the background, never waited for: over about a hundred worktrees
it takes most of a minute (ticket 3545,
[ADR-0167](../../../docs/adr/0167-the-trim-after-fast-gates-once-a-day-in-the-background.md)).
Its line says it started, or that it ran in the last day; starting it
costs about a second, once a day. Its output is in `shuyi-trim/last.log`
under the repository's common `.git` folder;
deleting `shuyi-trim/stamp` there makes the next run start it again.
`SHUYI_NO_TRIM=1` turns both off; `--list` never trims. Run it alone with
`--dry-run` to see each worktree's `target/` size and what it would
delete, `--idle-days N`, `--merged` to empty all of `target/` of an
idle worktree whose branch (with commits of its own) or PR is merged, and `--stale-hashes` to
delete, in those profile folders (`deps/`, or a unit's folder in
`build/<package>/`), the older hashes of a crate
not read in the N days before the worktree's last build (ticket 2092,
[ADR-0123](../../../docs/adr/0123-stale-hashes-in-deps-read-by-last-access-against-the-last-build.md);
skipped, and said, where Windows doesn't update last access). Git Bash's
`ls -l`, `du` and `find` over a `target/` refresh its last access, and the
trim then finds less there.

On a `tNNNN-…` branch the hook's ticket lint reads the ticket from the
branch, as CI does: until the ticket is in `tickets/done/`, a push is
refused. Archive the ticket first (the `work-ticket` skill, §5), or push
a work-in-progress with `SHUYI_WIP_PUSH=1 git push` (`$env:SHUYI_WIP_PUSH
= '1'; git push` in PowerShell): every gate still runs, and the ticket
lint skips only its check that the ticket is done (`gates --fast --wip`,
ticket 3741), which CI keeps. Never `--no-verify`: the command guard
refuses it, and it would skip the pre-push hook's refusal of a forced
update too.

What holds for every game on the engine is the shipped skill
[`shuyi-gates`](../../../skills/shuyi-gates/SKILL.md): the gates a game
runs, what each finding of `lint` and the rules crate's fence means,
snapshots, a CI failure this machine doesn't reproduce, and why a gate is
never weakened to pass it. This skill holds only what is this
repository's: the engine's own crates and CI's jobs, the game at the next
pin, and Nick's machine.

## Environment facts

- Nick's machine uses the **GNU** Rust host toolchain
  (`x86_64-pc-windows-gnu`). **MSVC is not installed**; never add
  anything that needs it locally.
- Put MSYS2's `C:\msys64\mingw64\bin` on `PATH` before building.
- Install tools with `cargo install --locked <tool>`.

## The code gates (CI's `ci.yml`)

A change that can move what the tutorial's game draws also runs `cargo xtask
tutorial-tries --check` (CI's `tutorial-tries` job, ticket 2818). It takes
minutes, as it builds a copy of a step for each picture; name a try to check
only it. `cargo xtask gates` runs it when the diff touches what a game is
built from (below), the tutorial's steps (`site/tutorial/`), its pictures
(`site/static/tutorial-tries/`), the book's pages or its game
(`site/snippets/`), or the runner (`crates/xtask/src/tries.rs`). After a change on purpose, `cargo xtask tutorial-tries` remakes them:
look at each picture before you keep it.

A change to a step, to the book's exercises or to `site/exercises/` also runs
`cargo xtask exercises` (CI's `exercises` job, ticket 2828): it copies each
step with its exercises' checks compiled in, and runs fmt, Clippy and the
checks' tests in each copy. Name a step to check only it. `cargo xtask
gates` runs it when the diff touches what a game is built from, the
steps, `site/exercises/`, the box-pusher pages, or the runner and what it
calls (xtask's `exercises`, `book`, `llms` and `tries`).

**What a game is built from** (`builds_a_game` in `gates.rs`): the
crates' code under `crates/` (not xtask's, and not a test's: a `tests/`
or `benches/` folder, a `tests.rs`, a `.snap`), `templates/`, `skills/`,
`targets/`, `.cargo/`, `docs/modules.ron`, `LICENSE-MIT`,
`LICENSE-APACHE`, and the root's `Cargo.toml`, `Cargo.lock` and
`rust-toolchain.toml`. A diff touching none of those, such as a crate's
test or `tools/compile-budget.ron`, builds no game locally.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --features shuyi-app/capture,hello-grid/capture --locked -- -D warnings   # pedantic: the workspace's lints
cargo test --workspace --locked --no-fail-fast   # without --no-fail-fast cargo stops at the first failing test binary
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo xtask check-doc-examples   # each entry point of tools/doc-entry-points.ron has a Rust code fence in its own doc comment (ticket 2842)
cargo deny --all-features check   # as CI's action: the features off by default too
cargo machete
```

CI's `test` job runs the tests on nextest (`cargo nextest run --workspace
--locked --no-fail-fast --profile ci`), each test in its own process,
then the doctests with `cargo test --workspace --locked --doc
--no-fail-fast` (ADR-0206). Locally `cargo test` stays the command: it
runs the same tests, and a person needs no nextest. A test that fails
only in CI may rely on sharing a process with other tests (a global, the
working directory, a fixed temporary path): reproduce it as CI runs it,
with `cargo install --locked cargo-nextest` once, then:

```bash
cargo nextest run -p <crate> --profile ci
```

`cargo test` also checks the skill pack (`crates/cli/tests/it/skills.rs`).
To see its problems alone:

```bash
cargo shuyi check-skills skills --tickets tickets/open
```

The web build of the examples, from each example's folder (CI's `wasm`
job; the page goes to its `dist/web/`):

```bash
for dir in examples/*/; do (cd "$dir" && cargo shuyi web --release); done
```

Each example that lists `targets` in its `shuyi.ron` fits them (ADR-0008
§1; CI's `wasm` job), from its folder:

```bash
for dir in examples/*/; do (cd "$dir" && cargo shuyi check --target all); done
```

The script runtime builds for the web (CI's `wasm` job, ticket 2101):

```bash
cargo clippy --target wasm32-unknown-unknown -p shuyi-script --lib --locked -- -D warnings
```

The crates' layers (CI's `checks` job, ADR-0032): which engine crate
depends on which, the outside crates of the pure ones, no device crate
below any crate but the backend's, and the float ban in the simulations,
as `tools/layers.ron` writes them. A new engine crate, engine edge or
outside crate of a pure crate adds its line there in the same PR.

```bash
cargo xtask check-layers
```

No two workspace packages build a binary, or an example, of the same
name (CI's `checks` job, ticket 2056): Cargo writes them to one file, and
on Windows the MSVC linker fails when both link at once.

```bash
cargo xtask check-targets
```

A crate that copies the workspace's lints instead of inheriting them
(`[lints]` without `workspace = true`, because Cargo can't override one
inherited lint) holds every `[workspace.lints]` entry at its level
(CI's `checks` job and `--fast`, ticket 3261). Only the entries the
allowlist in `crates/xtask/src/lint_copy.rs` names for that crate differ:
`unsafe_code` in the backends and `shuyi-alloc-count`. A new lint in the
workspace is added to each copy.

```bash
cargo xtask lint-copy
```

The publish list (CI's `checks` job, ADR-0152): every engine crate is
published at the workspace's version, every other member says
`publish = false`, and an engine crate's dependencies on the others come
from `[workspace.dependencies]`, pinned with `=` (dev-dependencies stay
path-only). CI also checks each name is held on crates.io (`--index`,
which needs the network) and packages the fourteen together
(`cargo package --no-verify --exclude-lockfile`; see ADR-0152 §3).

```bash
cargo xtask check-publish
```

The modules (CI's `modules` job, ADR-0009): no default crate depends on
one; each has a README, its `[package.metadata.shuyi]` and a row in
`docs/modules.md`; its answers are in `docs/modules.ron`; alternatives
name each other; and each feature of the `shuyi` crate names a row, but
the default engine's own (`std`, `app`, …) and its kits (`grid`,
`dialogue`, `cinematic`, `bots`: ADR-0173). Then the default crates
without their kits, and `shuyi-ui` with each kit off in turn; the `shuyi`
crate as the default engine, with each module's feature alone (`cargo
build -p shuyi --features <feature>`, for each), and with every one:

```bash
cargo xtask check-modules
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,dialogue,cinematic --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,grid,cinematic --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,grid,dialogue --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-core --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-platform --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi --no-default-features --features std,app --locked
cargo build -p shuyi --locked
cargo test -p shuyi --all-features --locked
```

The crates a Playdate game builds without `std` (CI's `no-std` job,
ADR-0008 §5). Add the target once:

```bash
rustup target add thumbv7em-none-eabihf
```

It builds on Windows with the GNU host toolchain. A library build for
the target needs no linker for the target: only the build scripts and
proc macros are linked, for the host, by MSYS2's `gcc` as usual.

```bash
cargo build -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-alloc-count -p shuyi-procgen -p shuyi-ecs --no-default-features --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-core --no-default-features --features bots --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-ui --no-default-features --features grid,dialogue,cinematic --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-assets --no-default-features --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-assets --no-default-features --features sfx --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-assets --no-default-features --features json --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-ui --no-default-features --features raster --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-platform --no-default-features --features capture,grid,dialogue,bots --target thumbv7em-none-eabihf --locked
RUSTFLAGS="--cfg shuyi_playdate_sdk" cargo build -p shuyi-playdate --target thumbv7em-none-eabihf --locked
cargo build -p hello-grid --lib --no-default-features --features playdate --target thumbv7em-none-eabihf --locked
cargo xtask check-no-std   # no `std::` path outside cfg(feature = "std") in those three
CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-sound -p shuyi-procgen -p shuyi-ecs --no-default-features --locked --no-fail-fast
```

The first builds them without the default engine's kits, the next two
with them (ADR-0173). The last runs their tests without `std` on the
host, the headless backend's included, every kit's too (each crate's
dev-dependency on itself names them), and fails on a warning in them. It denies warnings
with cargo's `build.warnings` setting, not `RUSTFLAGS`: the flags are
part of every unit's hash, so a `RUSTFLAGS` of its own built each
dependency again (ticket 2079).

Code that needs `std` goes behind `cfg(feature = "std")`: on the line
with its `std::` path, or in a module whose file starts with
`#![cfg(feature = "std")]`. A test that needs `std` (an asset converter,
`catch_unwind`) gets `#[cfg(feature = "std")]` too.

## The real window (CI's `render` job, CI only)

The `render` job (ADR-0052) runs the render card (`shuyi-app`'s
`render_card` example: every kind of thing a frame draws) and Hello,
Grid's plan in their windows under Xvfb with Mesa's llvmpipe, and
compares each capture with the raster. It needs Xvfb, so it runs in CI
only. On Linux (a dev container, a cloud
agent's), after `bash scripts/setup-linux.sh`:

```bash
sudo apt-get install -y --no-install-recommends xvfb libgl1-mesa-dri mesa-utils
cargo build -p shuyi-app --example render_card --features capture --locked
SHUYI_CAPTURE_OUT=target/capture/card LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "-screen 0 1280x1024x24" target/debug/examples/render_card
cargo build -p hello-grid --features capture --locked
SHUYI_CAPTURE=examples/hello-grid/capture/frames.ron LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "-screen 0 1280x1024x24" target/debug/hello-grid
```

It exits 0 when every capture passes, 1 when one fails, 2 when the plan
can't run; the pictures and `capture.txt` are under `target/capture/`.
On any desktop the card and the plan run in a real window, without
Xvfb: `cargo run -p shuyi-app --example render_card --features capture`,
and `SHUYI_CAPTURE=examples/hello-grid/capture/frames.ron cargo run -p
hello-grid --features capture`.

## The web build in a browser (CI's `web-render` job, CI only)

The `web-render` job (ticket 2019) opens every example's web build, Hello,
Grid's capture build and the render card in headless Chromium with
`tools/web-check/check.py`, and fails on a console error, a page error, a
failed request or a canvas of one colour. It needs Python 3 and
Playwright, so it isn't one of these gates. Its wasm32 clippy step is in
the `wasm` job:

```bash
cargo clippy --target wasm32-unknown-unknown -p shuyi-app --features capture,link --lib --examples --locked -- -D warnings
```

Running `check.py` by hand: `crates/cli/web/README.md`, *Checked in CI*.

## The MCP server with a real client (CI's `mcp-client` job, CI only)

The `mcp-client` job (ticket 3462) checks `shuyi mcp` with the official
MCP Python SDK's client, `tools/mcp-check/check.py`, on 2025-11-25 and
on 2026-07-28 (its tasks and its `roots/list`), and fails naming the
call. It needs Python 3 and the SDK in a venv, so it isn't one of these
gates. By hand (on Windows, `pip install mcp==2.3.0`: the hashed
`requirements.txt` is Linux's):

```bash
python3 -m venv target/mcp-check && target/mcp-check/bin/pip install --require-hashes -r tools/mcp-check/requirements.txt
cargo build -p shuyi-cli --bin shuyi
target/mcp-check/bin/python tools/mcp-check/check.py --shuyi target/debug/shuyi --project examples/hello-grid
```

## The performance budgets (CI's `bench` job, CI only)

The `bench` job (ticket 3008) runs `shuyi bench` on Hello, Grid twice and
fails on a number over a target's budget, or a frame whose instruction
count differs between the runs; then it checks the toy's fixtures
(`crates/cli/toy/bench/`). Counting instructions needs Valgrind, which
runs on Linux only, so it isn't a local gate on Windows. Locally, the
rest of it (the heap's peak and the packages) runs without Valgrind:

```bash
cd examples/hello-grid && cargo shuyi bench --no-instructions
```

In WSL with Valgrind and Rust, `cargo shuyi bench` counts them too. The
budgets, the proxies and the scenarios: [`docs/targets/README.md`](../../../docs/targets/README.md).

## The sound parity gates (CI's `sound-parity` job, CI only)

On a pull request or a push that changes a sound path, the `sound-parity` job
records what the backend really emits, natively and in Chromium, and holds it to expected
signals and to its speed budget. It needs PulseAudio on Linux and takes minutes,
so it isn't one of these gates. Its own tests are `cargo test -p xtask
sound_parity`. Running it by hand, and what its cells mean:
[`tools/sound-parity/README.md`](../../../tools/sound-parity/README.md).

`shuyi-sound` builds without `std`, for its core and mixer, and with its
adapters on the targets they serve:

```bash
cargo test -p shuyi-sound --all-features --locked
cargo xtask sound-parity mixer
cargo build -p shuyi-sound --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-sound --all-features --target wasm32-unknown-unknown --locked
```

**Setting or moving a limit** (#258, #312): find the lean, fix its cause,
never widen a limit; name the runs beside each limit. A cell that fails
now and then is measured, not argued: run the pair N times on one commit
with the calibration workflow (*When CI fails but local passes*,
`-f job=sound-parity`), find where the loss fell in the failing runs'
artifacts (`sound-parity-run-<n>`), and fix that. A limit that still moves
names the calibration run beside it in `tools/sound-parity/budget.ron` and
raises its `version`.

## Golden tables (CI's `determinism` job)

Golden tables (`shuyi_assets::golden`, ticket 2116) pin values a build
gives: a decoded asset's `state_hash` (`crates/assets/tests/golden/formats.ron`),
a record's state hash at each step (`examples/hello-grid/tests/golden/hello-grid.ron`),
a script's rendered samples (`crates/sound/tests/golden/mix.ron`).
Their tests have `golden` in their names. They run:

- natively in the `test` job, on x64 (Windows, Linux) and ARM64 (macOS);
- on wasm32 under wasmtime in the `determinism` job, with every unit and
  integration test of `shuyi-core`, `shuyi-assets`, `shuyi-ui`,
  `shuyi-platform` and `shuyi-sound`, and Hello, Grid's and Snake's
  `golden` tests.

A table's test that fails prints the rows that moved and the new table.
Bless it, which runs the golden tests, writes each table they print and
runs them again:

```bash
cargo xtask golden --bless
```

New rows are not a break. A changed or removed row is: add a `Breaking:`
line naming the table (`Breaking: shuyi-assets: formats.ron "lights:
lights": <what a game sees>`) to the ticket's completion notes. If you
didn't mean to move it, find what did.

The wasm32 run is not a local gate. It needs the target and wasmtime at
the version CI pins:

```bash
rustup target add wasm32-wasip1
cargo install --locked wasmtime-cli@49.0.3
```

Run it with the job's runner and two commands before pushing a change to
number code, hashing, a decoder or the pack (in Git Bash, from the
repository root):

```bash
export CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime run --dir=$PWD::$PWD --env=CI=true --env=INSTA_UPDATE=no --env=INSTA_WORKSPACE_ROOT=$PWD"
cargo test --target wasm32-wasip1 --locked --no-fail-fast --lib --tests -p shuyi-core -p shuyi-assets -p shuyi-ui -p shuyi-platform -p shuyi-sound -p shuyi-script -p shuyi-net -p shuyi-procgen -p shuyi-ecs -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p hello-grid --no-default-features --test golden -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p snake --no-default-features --test golden -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p trails --no-default-features --test golden -- --nocapture
```

On Windows only `-- golden` passes in the first: the snapshot tests open
the Windows paths compiled into them, which WASI can't. On Linux (or in
a Linux container) both pass whole. A test that needs threads or
unwinding, which WASI preview 1 lacks, gets `#[cfg_attr(target_os =
"wasi", ignore = "…")]` saying so; any other test that fails on wasm32 is
a determinism bug, never ignored.

A new example with a golden table adds its own step to the job: `cargo
test --target wasm32-wasip1 -p <example> --no-default-features --test
golden`, its window feature off, as Hello, Grid's is.

## A new game from each template (CI's `templates` job)

`shuyi new` makes a game from each template, and the made game runs its
own gates. `cargo xtask gates` runs both when the diff touches what a
game is built from (*The code gates*, above). From the repository root, for `grid` (made with
`--no-examples`, as CI makes it) and then `blank`:

```bash
cargo run -q -p shuyi-cli --locked -- new ../demo-grid --template grid --engine-path "$PWD" --no-examples
cd ../demo-grid
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo shuyi check
cargo shuyi check --target all
cargo shuyi check-keys
cargo shuyi check-skills .claude/skills
cargo shuyi lint
```

`templates/` is not in the workspace, so `cargo fmt --all` here never
formats its files; the made game's `cargo fmt --all --check` is what
catches them (rustfmt's import order has failed CI this way).

Two more steps of the job run only in CI: that the rules crate's fence
holds, and that `shuyi lint` finds what breaks the game's code (both on the
`grid` game, with code written to break them).

## The tutorial's steps (CI's `tutorial` job; the locks run locally)

Each step in `site/tutorial/` is a whole game with its own `Cargo.lock`
and a path dependency on the engine's crates. CI builds and tests each
with `--locked`, then fails if the job changed a file of the step
(ticket 2062).

**Steps 02 to 10 are made, not written** (ticket 2858, ADR-0168):
`01-new` is written by hand, each later step is the one before it plus
its patch, `site/tutorial-steps/patches/<step>.patch`, and each step's
`Cargo.lock` is its group's, in `site/tutorial-steps/locks/`. The
`tutorial steps` gate (`--fast`, and CI's `tickets` job) fails on a folder
that isn't what they make, naming the file. To change a step:

- **a change every step shares** (how a game starts, the template's
  files): make it in `site/tutorial/01-new/`, then
  `cargo xtask tutorial-steps --write`; it reaches each later step that
  has the lines;
- **a change to one step**: edit its folder, then
  `cargo xtask tutorial-steps --record NN` (its number); that writes its
  patch and the next step's, so the next step stays as it was. To carry
  the edit on, edit the later folders too and record each;
- when an edit changes lines a later patch reads, `--write` makes the
  steps before it and stops there, naming the patch: make the edit in that
  step's folder too (and in each later one that should have it), then
  `--record` its number, and `--write` again.

```bash
cargo xtask tutorial-steps --record 05   # after editing site/tutorial/05-undo/
cargo xtask tutorial-steps --check
```

**A change to the engine's dependencies** (a crate added, removed or
moved, an engine crate's version) refreshes the locks in the same PR,
without moving anything else in them, and keeps them with `--locks`. The
local `tutorial locks` gate (ticket 2073) finds a stale lock in seconds:
it runs `cargo metadata --locked` in each step when the diff touches a
`Cargo.toml` or `Cargo.lock` under `crates/`, the root's,
`site/tutorial/` or `site/tutorial-steps/`, and fails naming the step.
Building and testing the steps stays CI's.

```bash
for step in site/tutorial/*/; do (cd "$step" && cargo metadata --format-version 1 > /dev/null); done
cargo xtask tutorial-steps --locks
git status --short site/tutorial site/tutorial-steps
```

To run one step as CI does, from its folder:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --features box-pusher/tools --locked -- -D warnings
cargo test --workspace --locked
```

## The skill pack's worked examples (CI's `skills` job)

Each skill in `skills/` has a worked example, `example.ron`, that runs on
a game fresh from `shuyi new` (ADR-0043). CI runs them all, in three
shards. `cargo xtask gates` runs them all when the diff touches what a
game is built from (*The code gates*, above) or their runner
(`crates/xtask/src/skills.rs`, `script.rs`). By hand, run the examples
of the skills a change touches, or of every skill when a change touches
the contract, a problem code or a template:

```bash
cargo xtask skill-examples shuyi-gates shuyi-test   # or no names for every one
```

The games are made in `target/skill-examples/<skill>` (`shuyi new` builds
in this repository's target folder), and build in
`target/skill-examples-build` with no incremental cache.

## A game's compile times (CI's `compile-times` job)

CI times a new `grid` game on Linux and Windows (ADR-0049): its clean
build, its rebuild after a one-line change in `main.rs` and the same for
`cargo check`, and counts a new `blank` game's crates. It fails when the
median rebuild is over `tools/compile-budget.ron`'s number for the
runner's OS, or the count is over its `dependencies`. A change that adds
a crate to a new game raises that number in the same PR, so each new
dependency is a choice. Locally, on a change to the templates' setup, the
profiles or the engine's dependencies (the numbers are this machine's,
not the budget's):

```bash
cargo xtask compile-times   # --json for JSON; the games are made in target/compile-times
```

A slow rebuild is never fixed by raising the budget: find what grew
(`cargo build --timings` in `target/compile-times/timed`) first.

## What the compiler tells a game (CI's `checks` job)

The traits a game implements carry `#[diagnostic::on_unimplemented]`, so
a missing impl says what to write and where to read (ticket 2510). Each
fixture in `crates/xtask/compile-messages/` misses one impl, and its
`//~ <text>` lines at the top are text its errors must hold. The command
checks them all as one package in `target/compile-messages/`, and fails
a fixture that compiles or whose errors lack a text:

```bash
cargo xtask compile-messages   # one `cargo check` of the engine and the 18 fixtures
```

A changed attribute's text changes its fixture's `//~` lines in the same
PR. A new trait a game implements gets the attribute and a fixture.

## The repository's own checks (CI's `tickets` job)

They run on every PR, docs-only ones too:

```bash
cargo xtask ticket-lint --pr-branch "$(git branch --show-current)" --pr-title "[NNNN] <title>"   # the title the PR will have, as CI does; without them on main
cargo xtask changelog > /dev/null   # every done ticket's Breaking: block parses (ticket 2804)
cargo xtask check-links   # relative links in every *.md (but the ADR index's table, the bot's), and the docs/ paths Rust comments name under crates/ and examples/, resolve (no network); no crate's rustdoc but xtask's names a ticket, a game ADR or Nick (docs/README.md rule 4)
cargo xtask template-lines --check   # a new `blank` game's code within tools/line-budget.ron's cap, and less than 10 under it (ticket 2512); prints each template's and example's code, tests, data and setup
cargo xtask check-pins    # actions pinned by SHA, one SHA each, templates' workflows in dependabot.yml, templates' requirements = the root's; no matrix `include` adds back what its `exclude` drops (ticket 3928)
cargo xtask check-workflows   # every cache saved from the default branch only: each rust-cache step's save-if, no actions/cache, each actions/cache/save's if, a key naming each matrix value of workspaces: (ticket 3923, ADR-0207); a job after a job whose if: calls always()/cancelled()/failure() calls one too (ticket 3953)
cargo xtask check-toolchain   # one pinned Rust: the templates' channels, rust-version, Dependabot (the bump-rust skill)
cargo xtask ci-jobs --check   # each job of ci.yml has a row of tools/ci-jobs.ron, and one under 90 seconds is a step of `lint` or `checks` or says why it stands alone (ticket 3593, ADR-0188); `--measure` writes the medians of the last runs
cargo xtask check-devcontainers   # the book's dev container builds every step of site/tutorial/ and keeps the root's image and setup (ticket 2837); the steps resolve one set of features, native and web (`cargo tree`, ticket 2839)
cargo xtask check-docs    # every *.md has a row in the docs map, docs/README.md; no two ADRs share a number
cargo xtask check-paths   # no tracked path over 150 characters: a game's Windows checkout by Cargo adds about 80 (ticket 2071)
cargo xtask check-merges  # no merge commit in origin/main..HEAD changes a file or line beyond resolving its parents (ticket 2065); CI: --base HEAD^1 --head HEAD^2
cargo xtask docs-rules    # each rule of tools/docs-rules.ron whose paths changed has a home changed or its mark's line in the ticket's notes (`Skills: none, <why>`, ticket 3534); locally it warns; CI: --base HEAD^1 --pr-branch --pr-title fails
cargo xtask mend-merges   # splits each such merge no remote has yet into the merge and a commit of its own changes, same files (ticket 3532); the post-commit hook runs it
typos                     # install with `cargo install --locked typos-cli`; words to allow go in _typos.toml
```

The PR's ticket comes from the title first (`tickets/README.md`, *Pull
requests*): `[NNNN] …` must be in `done/`; `Ticket NNNN: …` changes only
tickets, read against where the branch left `origin/main` (or `--base
<rev>`). A title naming no ticket on a branch naming none fails.

The ticket lint checks `game#NNNN` and `crew#NNNN` ids in `blocked_by`
against the game's and Shuyi Crew's tickets with `gh api`, or against a
local checkout with `--game-repo <path>` or `--crew-repo <path>`. With
neither it warns and skips them; CI has no access to the game
repository, so check a `game#` id locally when you add one.
It also warns on a clause in an open ticket, or in a doc under `docs/`
(not `docs/adr/` or `docs/ROADMAP.md`), that waits on a done one ("if
NNNN is done", "once NNNN lands", "either order with NNNN", "waits for
NNNN"; the forms are in `find_clauses`' doc comment); the PR closing a
ticket settles the clauses that name it (the `work-ticket` skill, §5).
On CI the warnings show on the PR. It fails a done ticket with a `- [ ]`
box under *Acceptance criteria* that has no `(not done: why)`, or a
`- [x] ~~…~~` one: a criterion not done is `- [ ] ~~…~~ (not done:
why)`, unticked (ticket 3554). It fails a clause in an
open ticket that names another open ticket, not in its `blocked_by`,
whose text never names it back: write the other side there (the
`write-ticket` skill, *Check the dependency chain*). It fails an open,
non-parked `status: blocked` ticket whose blockers are all done. In the
ticket the PR moves to `done/`, it warns on a promise of later work that
names no ticket, fails a `game#NNNN` with no `Game:` line, fails a
`(not done: …)` that names no ticket and says no `dropped,`, and warns
when it has one and keeps the title it had on the base (the
`work-ticket` skill, §5).

### A new CI job, or a step of one (ticket 3593)

Most of `ci.yml`'s jobs start together, right after `changes`, and the
account runs a fixed number at once. A check that takes seconds is a
step of a host job with the same `needs`, not a job of its own: `lint`
for one that builds nothing (fmt, machete, zizmor, cargo-deny), `checks`
for one that builds the workspace (the docs, docs.rs, the compiler's
messages, the layers). Give a new job its row in `tools/ci-jobs.ron`
with the seconds you expect of it; `cargo xtask ci-jobs --check` fails
one under 90 seconds whose row says no reason to stand alone (another
runner, another token, a reusable workflow's contract, a result job:
ADR-0188). Once it has run, `cargo xtask ci-jobs --measure` (or
`--branch <yours>` on the PR's own runs) writes the measured medians.

A new `Swatinem/rust-cache` step carries the `save-if` of every other
(`workflows.rs`' `SAVE_IF`), so only the default branch saves a cache: a
pull request's caches would evict the default branch's, which every
pull request restores (ticket 3923, ADR-0207). A job that runs only on a
pull request shares a default-branch job's cache by its `shared-key`
when the two build the same thing. `cargo xtask check-workflows` fails a
step without it.

### A new check over repo-wide state (ticket 3906)

No PR re-runs on its base before it merges (no up-to-date rule, no merge
queue: Nick, 2026-11-28). So a check whose answer can change when
another PR merges, one that reads every ticket, every ADR, a whole
file's size or a list made from them, breaks `main` on the next merge of
two PRs that each passed it: four times in the retro of 2026-12-04. Such
a check is one of three kinds, and its PR says which, and why:

1. **Written by the bot on `main`.** The adr-index bot
   (`.github/workflows/adr-index.yml`) writes it after each merge, a PR
   leaves it as its base has it (`check-docs`, `--untouched`), and the
   ticket lint only warns that it is stale: the ADR index (ADR-0182), the
   roadmap's `(done)` marks and its list *Left before the release*
   (3906). Add its step to that workflow, and its paths to its `push`.
2. **Tolerant of a parallel merge.** It warns within a margin, and fails
   only past it, as `llms-full.txt`'s size does with `FULL_MARGIN_BYTES`
   (2876).
3. **One only a person can settle.** It stays an error, and a red
   `main` reports it (3580's issue): `check_blockers`, where one PR adds a
   ticket to 2005's chain and another moves its milestone to `After MVP`,
   and only a person chooses between the milestone and the blocker.

A check of the PR's own diff (its ticket, its files) is none of these:
two PRs can't break it together.

## The website (CI's `site` job)

CI runs it on every PR; `cargo xtask gates` runs it when the diff
touches `site/`, the problem codes (`crates/cli/errors/`), Hello, Grid
(the playground's files) or `tickets/` (the feature cards).

Most of `site/` is website-only: neither code nor docs to CI's
classifier (ticket 3501; the comment at the top of
`.github/workflows/changes.yml`). A diff of the site's templates,
styles, scripts or data runs this job and none of the Rust ones. The
parts a code job or a crate's test reads stay code: `site/tutorial/`,
`site/exercises/`, `site/snippets/`, `site/static/tutorial-tries/` and
`site/config.toml`. It needs
[Zola](https://www.getzola.org/) on `PATH` and, on Windows, Git's
`bash`:

```bash
bash site/errors.sh          # the problem codes' pages, which the book links
cargo xtask site-data --site site
bash site/copy-playground.sh
bash site/copy-previews.sh   # each example's preview.png, for the Examples cards
bash site/copy-shots.sh      # each example's shots/, the book's pictures
(cd site && zola check --skip-external-links)
cargo xtask check-book
bash site/check-build.sh    # builds twice, with two base URLs, and checks both
```

## The engine's own input and text rules (CI's `test` job)

`check-keys` and `check-text` over the engine's code, as the root
`shuyi.ron` sets them (ticket 2006): no key named outside the key
pipeline, no engine screen's text written as a literal. Each finding has
a problem code, a file and a line. The `rules` limit in the answer is
expected: the engine's own layers are `cargo xtask check-layers`'.

```bash
cargo run -q -p shuyi-cli -- lint
```

A new file that names keys by design goes in `key_files` with the reason
beside it; never loosen the checks to pass.

## The public API (CI's `api` job)

Not a local gate: it needs a nightly and two tools. CI runs it on every
PR that changes a crate (ADR-0038): it shows what merging adds to the
public API of every engine crate, and fails a break that the PR's
ticket (its title's, else its branch's) has no `Breaking:` line for (the `work-ticket` skill, §5). It also
fails a change to the public API that changes no file of the book
(`site/content/learn/`, `site/snippets/`) when the ticket's notes have no
`Book:` line saying why (ticket 2815), and a change to the contract's
`VERSION` other than one over the base's (ticket 2052). And it fails a
line of the head's listing that names an outside crate (a normal
dependency of that crate, or any crate those reach not through an engine
crate, as `miniquad` through `macroquad`: a listing names a type by the
crate that defines it, ticket 2090) ADR-0119 doesn't allow there, as
`OUTSIDE_CRATES` in `crates/xtask/src/api.rs` holds it (ticket 2089).
Before pushing a change you think
breaks, run it from the repository root:

```bash
cargo xtask api --pr-branch "$(git branch --show-current)" --pr-title "[NNNN] <title>"   # against `git merge-base HEAD main`; without --pr-branch, no rule
```

`API_CRATES` in `crates/xtask/src/api.rs` is the catalog: a new engine
crate left out of it fails the check, naming the crate. Each crate is
checked once, on the host, in a debug build, with every feature it has,
the same in both tools, but where an entry says why it leaves one out.
`shuyi-playdate` is checked without the SDK, so its `device` module
and the arms of `main!` are not. A feature added to an engine crate goes
in its entry, or in the test's `LEFT_OUT` with the reason in the entry:
a test fails on one in neither. A side whose manifest lacks the feature
yet builds without it. That file's docs say the same. A feature added to
an entry goes in its crate's `[package.metadata.docs.rs]` list too: docs.rs
shows what this check judges, and a test fails on a list that differs
(ticket 2872, the next section).

A proc-macro crate (`shuyi-embed-macros`) is in `UNCHECKED` there, with
its reason: `cargo-semver-checks` reads library targets only, and fails
on one. It is listed on both sides like every crate and never
semver-checked; each line its listing loses is a break instead (a
`listing_line_removed` finding), which needs its `Breaking:` line. A
test fails on a proc-macro crate missing from `UNCHECKED` (ticket 3506).

Without a tool it prints the line that installs it (`cargo install
--locked …`, `rustup toolchain install nightly-… --profile minimal`).

It runs from a worktree under `.claude/worktrees/` on Windows, too
(ticket 2061). The base is checked out in `target/api-base` and built in
`target/api-base-target`; `cargo-semver-checks` builds in
`target/api-semver`, its `CARGO_TARGET_DIR`. Left to its own folder, a
build script's path there reached 260 characters from a long worktree's
name, and Windows starts no program at such a path ("could not execute
process … (never executed)"), even with long paths on.

Several worktrees can run it at once: each removes only its own
`target/api-base`, by its absolute path (ticket 3939). Named
`target/api-base`, git matched another worktree's tree by the end of its
path and removed it mid-run, which failed that run with "The directory
name is invalid (os error 267)". A command whose folder is gone now says
so, naming the folder.

## The docs as docs.rs builds them (CI's `checks` job, CI only)

Not a local gate: it needs the api check's nightly (`NIGHTLY` in
`crates/xtask/src/api.rs`). docs.rs builds each crate as the root of its
own build, offline, on a nightly, with the features of its manifest's
`[package.metadata.docs.rs]`, which are its `API_CRATES` entry's, and
`--cfg docsrs`, which with `#![cfg_attr(docsrs, feature(doc_cfg))]` in its
root labels each item with the features it needs. The `docs` gate builds
only the default features, so a broken intra-doc link behind a feature
shows here alone (ticket 2872). To reproduce a failure, from the
repository root:

```bash
rustup toolchain install nightly-2026-08-16 --profile minimal   # once
cargo xtask docs-rs shuyi-ui   # one crate; without a name, every crate of API_CRATES
```

It copies the workspace's files to `target/docs-rs/tree`, drops the
root's `[patch.crates-io]`, makes each crate's copy the root of a
workspace of its own with the repository's `Cargo.lock` beside it, then
runs `cargo fetch` and `cargo +<nightly> rustdoc --lib --offline --locked`
with `RUSTDOCFLAGS="--cfg docsrs -D warnings"` and no `RUSTFLAGS`, all in
`target/docs-rs/target`. A failure names the crate and rustdoc's first
error. After `shuyi-platform` it checks that `Harness`'s page carries the
`harness` feature's label. A feature of `LEFT_OUT` in
`crates/xtask/src/docs_rs.rs` is emptied in its crate's copy, with the
optional dependencies only it names, for the reason written there.

On Windows it documents for the host, not docs.rs's
`x86_64-unknown-linux-gnu`: the links are the same, and CI's runner is
that target. The website's `/api/` is built with the same lists, on
stable and so without the labels: `cargo xtask docs-rs --features-flag`
prints them as one `--features` value (`pages.yml`).

## The game at the next pin

An API change here breaks the game when it moves its pin
(`shuyi-engine.rev` in the game repository). The ticket's `Breaking:`
lines tell the game's pin bump what changed and what to do. Before
pushing one, build the game against this working copy: in the game's
checkout, `cargo xtask engine` puts this repository in its
`shuyi-engine/` folder, and `cargo test --workspace` there builds the
game on it.

## Coverage and SonarCloud

Not a local gate. CI's `coverage` job runs `cargo llvm-cov` without
`shuyi-app` and the SonarCloud scan (ADR-0017). Findings come back as
`sonar` GitHub issues (the `sonar-fix` skill), not as a failing check.

The web shell's own JS (`crates/cli/web/*.js`) is measured too (ticket
3598): the `web-render` job runs its tests in headless Chromium,
`check.py js-tests crates/cli/web`, and boots the examples with
`--coverage`, and the `coverage` job's scan reads the lcov file they write
(`target/web-check/js-coverage.lcov`). A change to a plugin gets cases in
`tools/web-check/js-tests/index.html`, or Sonar counts its new lines as
uncovered. To run them by hand, with the checker's venv
(`crates/cli/web/README.md`, *Checked in CI*):

```bash
.venv/bin/python tools/web-check/check.py js-tests crates/cli/web
```

Never leave a file of ours out with `sonar.coverage.exclusions`: only the
vendored `mq_js_bundle.js` and `sapp_jsutils.js` are.

## Mutation testing

Not a local gate: never run `cargo mutants` on Nick's machine. CI runs it
on every PR's diff, in shards, with nextest as the test runner. If CI
reports `MISSED` mutants in code you wrote, add an assertion that would
fail under each one. `#[mutants::skip]` is allowed only with a comment
explaining why the code is untestable, never to pass the gate.

## Snapshots (insta)

The rule is `shuyi-gates`': read the new snapshot and decide whether the
change is meant. Here a failing snapshot test writes `*.snap.new`, and
`cargo insta accept` takes it once you have; `cargo insta review` is
interactive and won't work here.

## When CI fails but local passes

`shuyi-gates` has the general case. Here, also: CI's Windows runners
build with MSVC and Nick's machine with GNU, and a red `main` may be
`main`'s own break: check the latest `main` run before blaming your
branch.

**A flake is written down, never just re-run** (ticket 2064):

- `tools/flaky.ron` lists the cells known to fail now and then, each with
  its open ticket, the day it was seen, its measured rate and the runs
  that measured it. When every failed job of a CI run failed on listed
  cells, CI re-runs it **once** by itself (`flaky-rerun.yml`), and the
  re-run's `ci-result` names the entries in a warning. A cell not listed
  gets no re-run.
- A re-run you start by hand goes in the PR body with its run link and
  what failed. The re-run's `ci-result` warns with what the attempt
  before it failed on.
- A second sighting of the same flake gets an entry in `tools/flaky.ron`
  and a ticket (the `write-ticket` skill), with its rate measured.
  `ticket-lint` fails an entry whose ticket is done: the PR that fixes a
  flake removes its entry.
- To measure a rate, or calibrate a limit, run the job N times on one
  commit with `calibrate.yml`, never a scratch branch:

  ```bash
  gh workflow run calibrate.yml --ref <branch> -f job=<job> -f count=20
  ```

  It runs on the dispatched branch's tip (push the commit to measure
  there first); it takes no other ref, so that no run from `main` builds
  unreviewed code. Each run uploads its artifacts as `<job>-run-<n>`, and
  the `summary` job
  writes one table: each run's jobs and failed cells, and each cell's rate.
  Put the run's link in the notes. A job is offered once its jobs live in a
  reusable workflow that `ci.yml` calls.
