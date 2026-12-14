---
name: run-gates
description: Run the quality gates before pushing — locally `cargo xtask gates --fast` (fmt, typos, the ticket lint, the engine lint) plus `cargo clippy` and `cargo test` of the crates the diff touches; the full `cargo xtask gates` (clippy pedantic, tests, docs, cargo-deny, machete, the web build, the layers, the no-std build, the golden tables on wasm32, the skill examples, compile times and messages, links, the docs map, the pinned Rust, the website) is CI's, run locally one gate at a time only to reproduce a CI failure. Mutation testing runs in CI only. Use before every push, and whenever CI fails and you need to reproduce it.
---

# Run the local gates

## Before a push: the fast gates and the crates you touched

On Nick's machine a full `cargo xtask gates` takes about two hours for one
change; CI runs the same gates as parallel jobs on every PR. So before a
push, run only (ticket 3544,
[ADR-0166](../../../docs/adr/0166-fast-gates-locally-the-full-gates-in-ci.md)):

```bash
cargo xtask gates --fast                                   # fmt, typos, the ticket lint, the engine lint, the skill loaders when a skill changed
cargo clippy -p <crate> --all-targets --locked -- -D warnings   # each crate the diff touches
cargo test -p <crate> --locked
```

A crate the diff touches is one with a changed file under its folder;
add `-p` once per crate. A diff of Markdown, tickets or skills alone
needs `--fast` only. Paste the summary block `--fast` prints into the
PR's body (the `work-ticket` skill, §6): it says the gates CI alone runs.
A passing `--fast` also starts the trim of the idle worktrees in the
background, once a day ([the build folders](reference/build-folders.md),
ticket 3545); the push doesn't wait for it.

The full `cargo xtask gates` is CI's: push, read the jobs, and reproduce
the one that fails. Run a slow gate locally, alone, with the command its
reference file gives (the table below), only:

- to reproduce a CI failure on that gate, and then only that gate;
- for a `Breaking:` line: the game at the next pin
  ([`game-pin.md`](reference/game-pin.md)), which no CI job builds;
- for a Rust bump (the `bump-rust` skill): the full run, on the GNU
  host, as CI's Windows leg builds with MSVC.

The wasm32 golden run is CI's `determinism` job, on every code PR, and
the API check its `api` job, on every PR that changes a crate (the
`crates` filter): each is read after the push, not run before it
(ticket 3946).

Never weaken a gate to pass it, here or in CI.

## Each gate's reference

Read a file when its gate or CI job fails, or when a change adds to what
it checks. Each says what the gate checks and how to run it alone.

| Gate or CI job | Reference |
| --- | --- |
| fmt, clippy, tests, docs, deny, machete, the web build, the layers, targets, lint copy, publish, the modules, `no-std` (`lint`, `test`, `checks`, `wasm`, `modules`, `no-std`), and what a game is built from | [`code.md`](reference/code.md) |
| `render` (CI only) | [`render.md`](reference/render.md) |
| `web-render` (CI only) | [`web-render.md`](reference/web-render.md) |
| `mcp-client` (CI only) | [`mcp-client.md`](reference/mcp-client.md) |
| `bench` (CI only) | [`bench.md`](reference/bench.md) |
| `sound-parity` (CI only) | [`sound-parity.md`](reference/sound-parity.md) |
| `determinism`: the golden tables, natively and on wasm32 | [`determinism.md`](reference/determinism.md) |
| `templates`: a new game from each template | [`templates.md`](reference/templates.md) |
| `tutorial`, the tutorial's steps and locks, `tutorial-tries`, `exercises` | [`tutorial.md`](reference/tutorial.md), [`code.md`](reference/code.md) |
| `skills`: the skill pack's worked examples | [`skills.md`](reference/skills.md) |
| `compile-times` | [`compile-times.md`](reference/compile-times.md) |
| `checks`: what the compiler tells a game | [`compile-messages.md`](reference/compile-messages.md) |
| `tickets`: the repository's own checks, a new CI job, a check over repo-wide state | [`tickets.md`](reference/tickets.md) |
| `site` | [`site.md`](reference/site.md) |
| engine lint (`test`): the engine's own input and text rules | [`engine-lint.md`](reference/engine-lint.md) |
| `api`: the public API | [`api.md`](reference/api.md) |
| `checks`: the docs as docs.rs builds them (CI only) | [`docs-rs.md`](reference/docs-rs.md) |
| The game at the next pin (no CI job) | [`game-pin.md`](reference/game-pin.md) |
| `coverage` and SonarCloud | [`coverage.md`](reference/coverage.md) |
| `mutants` | [`mutants.md`](reference/mutants.md) |
| Snapshots (insta) | [`snapshots.md`](reference/snapshots.md) |
| When CI fails but local passes; flakes; `calibrate.yml` | [`ci-fails.md`](reference/ci-fails.md) |
| `target/`'s compression, seeding and trim | [`build-folders.md`](reference/build-folders.md) |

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
filter. A few gates add a narrower local rule, said in their reference
files: the website, the tutorial's locks, and the five gates that build
whole games (the two templates, the skill examples, the tutorial's tries
and the exercises), which run only when the diff touches what a game is
built from, or the gate's own paths (ticket 3501). CI still runs those
five on every code diff. `--fast` runs the skill loaders' check
(`sync-agent-skills.ps1 -Check`) only when a path under `.claude/skills/`,
`.agents/skills/` or `skills/`, or the script itself, changed; a full run
always does, as CI's `tickets` job (ticket 3946). A run stops at the first
failure, and prints on stdout a summary block:
`HEAD`, a row for each gate that ran or wasn't needed (with why), and
one line after the table naming the gates CI alone runs; `--list` gives
each of those its row and its reason. Paste the block into the PR's body
(the `work-ticket` skill, §6). The table of gates is in
`crates/xtask/src/gates.rs`; a test fails when `ci.yml` gains a job it
doesn't name.

What holds for every game on the engine is the shipped skill
[`shuyi-gates`](../../../skills/shuyi-gates/SKILL.md): the gates a game
runs, what each finding of `lint` and the rules crate's fence means,
snapshots, a CI failure this machine doesn't reproduce, and why a gate is
never weakened to pass it. This skill holds only what is this
repository's: the engine's own crates and CI's jobs, the game at the next
pin, and Nick's machine.

## Hooks

Set git's hooks up once per clone (`scripts/setup-linux.sh` does it on
Linux):

```bash
git config core.hooksPath scripts/git-hooks
```

Git runs them, whatever the harness:

- **pre-push** (`scripts/git-hooks/pre-push`) refuses a forced update of
  any branch and the deletion of `main` (ticket 3741), then runs `cargo
  xtask gates --fast` and `cargo xtask check-merges` over what each ref
  pushes, and refuses the push when one fails. On a branch that names no
  ticket it then notes the titles the PR may take (`cargo xtask pr-title
  --note`, ticket 3918).
- **post-commit** (`scripts/git-hooks/post-commit`) runs `cargo xtask
  mend-merges` after each merge commit: a merge that changes more than
  resolving its parents is split into the merge alone and a commit of its
  own changes, with the same files, among commits no remote has yet
  (ticket 3532), so a merge of `main` never needs a force-push or a new
  PR. If the pre-push hook refuses a merge anyway, run `cargo xtask
  mend-merges` and push again; never force-push.
- **post-checkout**, on Windows, compresses a new worktree's `target/`
  ([the build folders](reference/build-folders.md), which also say how a
  passing gates run trims the idle worktrees' caches).

On a `tNNNN-…` branch the hook's ticket lint reads the ticket from the
branch, as CI does: until the ticket is in `tickets/done/`, a push is
refused. Archive the ticket first (the `work-ticket` skill, §5), or push
a work-in-progress with `SHUYI_WIP_PUSH=1 git push` (`$env:SHUYI_WIP_PUSH
= '1'; git push` in PowerShell): every gate still runs, and the ticket
lint skips only its check that the ticket is done (`gates --fast --wip`,
ticket 3741), which CI keeps. Never `--no-verify`: the command guard
refuses it, and it would skip the pre-push hook's refusal of a forced
update too.

The command guard, `shuyi-guard` (`crates/guard`, ticket 3741; its crate
doc lists what it refuses), reads each shell command an agent runs, before
it runs. Claude Code (`.claude/settings.json`), Codex (`.codex/config.toml`,
once the project is trusted) and Cursor (`.cursor/hooks.json`) run it
through `scripts/guard-hook.sh`, which refuses the command too when the
guard can't build or run. Not covered: a bare MCP client or any harness
without a pre-tool hook that can refuse a shell call, and a session with
its hooks off (Claude Code's `disableAllHooks` or `--bare`, Codex's
`[features] hooks = false` or an untrusted project). There only the
pre-push hook's refusal of a forced update holds, and `--no-verify` skips
even that: `AGENTS.md`, *Environment*, lists the rules kept by hand.

## Scanners

CI also measures coverage, scans with SonarCloud, audits the workflows
with zizmor (in `lint`) and the code with CodeQL. A zizmor finding wrong
here goes in `.github/zizmor.yml`, with why. A Sonar finding is argued
with in `tools/sonar-triage/policy.jsonc`, never with `// NOSONAR` or
`#[allow]` (the `sonar-triage` skill; coverage and Sonar:
[`coverage.md`](reference/coverage.md)).

## Environment facts

- Nick's machine uses the **GNU** Rust host toolchain
  (`x86_64-pc-windows-gnu`). **MSVC is not installed**; never add
  anything that needs it locally.
- Put MSYS2's `C:\msys64\mingw64\bin` on `PATH` before building.
- Install MSYS2 with `winget install -e --id MSYS2.MSYS2`, then its
  compiler with `pacman -S mingw-w64-x86_64-gcc`.
- Install tools with `cargo install --locked <tool>`; `cargo-binstall`
  doesn't build there.
- On Linux, in a dev container or in a cloud agent's container, `bash
  scripts/setup-linux.sh` installs the C linker, `pkg-config`, the system
  libraries and the pinned Rust, and sets the hooks; `shuyi doctor` checks
  the same list.
