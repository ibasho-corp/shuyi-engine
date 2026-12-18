---
id: "4231"
title: "CI's install of the pinned Rust outlasts a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 4231 — CI's install of the pinned Rust outlasts a runner's network blip

## Context

4226 set `CARGO_NET_RETRY` and `RUSTUP_MAX_RETRIES` at the top `env:` of
every workflow that runs cargo or rustup, and `cargo xtask
check-workflows` (rule 7, `crates/xtask/src/workflows/retries.rs`) holds
it. That covers cargo's downloads. It doesn't cover rustup's first
download of a toolchain, which failed in PR run 49488286388
(2026-12-15, `sound-parity / sound-macos (macos-15-intel)`): "could not
download file from
'https://static.rust-lang.org/dist/channel-rust-1.100.0.toml.sha256'".

Read in rustup 1.29.1's source (tag `1.29.1`, as 4226 did):

- `src/dist/manifestation.rs`: `RUSTUP_MAX_RETRIES` (default 3) retries
  a **component's** download only, with `FixedInterval::from_millis(0)`:
  no wait between tries, so a blip of a minute uses them all at once.
- `src/dist/download.rs`, `download_hash` and `dl_v2_manifest`: the
  channel's manifest and its `.sha256` are fetched once, with no retry
  and no setting for one. `RUSTUP_DOWNLOAD_TIMEOUT` (default 180 s,
  `src/download/mod.rs`) bounds a connection, not a name that doesn't
  resolve.

So no environment variable makes rustup ride out a blip: something of
ours retries the install. A job's first `rustup show` (or the first
`cargo` through rustup's proxy, which installs the channel of
`rust-toolchain.toml`) is where it happens today.

`tools/flaky.ron` lists the log line in that job, naming this ticket.

## Nick input

None.

## Open questions

- Q1 [technical] Do the jobs' other rustup downloads (a nightly, the
  minimum Rust, `target add`, `component add`) go through the script too?
  | default: yes, the script takes rustup's command as its arguments
  (none: the pin), and the rule fails a bare rustup download | settled by
  agent: Scope, **In**
- Q2 [technical] `setup-linux.sh` installs the pin too, in jobs and dev
  containers: does it retry? | default: yes, through the script beside it,
  and a step running it counts as the job's install | settled by agent:
  Scope, **In**
- Q3 [fact] Can `playtest.yml`, a reusable workflow games call at an
  engine commit, run the engine's script? | default: no, a game's
  checkout has only its own files | settled by doc:
  templates/shuyi-default/stages/top-down-grid/.github/workflows/playtest.yml:35
- Q4 [fact] Does an install on the runner reach `cargo-deny-action`'s
  cargo? | default: no, it is a Docker action with its own Rust | settled
  by doc: .github/workflows/security.yml:34

## Scope

**In:**
- One command that installs the pinned toolchain (`rustup toolchain
  install`, which reads `rust-toolchain.toml` with no argument on rustup
  1.28 and later) and retries it on failure, waiting longer each time,
  for at least six minutes in all. The engine's in `scripts/` (bash, run
  as `bash scripts/<name>.sh` so it runs on the Windows runners too); the
  template's in its own files, as games don't have the engine's
  `scripts/`.
- Every job of `.github/workflows/` and of
  `templates/shuyi-default/**/.github/workflows/` that runs cargo or
  rustup runs it before its first such step (most jobs: in place of
  their first `rustup show`).
- `check-workflows` fails a job whose first step that runs cargo or
  rustup (as rule 7 finds them) isn't that command, with a failing
  fixture.
- Remove the entry naming 4231 from `tools/flaky.ron`.
- The script takes rustup's command as its arguments for every other
  rustup download in the workflows (`toolchain install <other>`, `target
  add`, `component add`), and the rule fails a bare one (Q1); a retried
  `toolchain install` of the job's own Rust counts as its install (the
  `msrv` job's).
- `setup-linux.sh` (the engine's and the template's) installs through it,
  and a step running it counts as the job's install (Q2).
- `playtest.yml` runs the caller's `scripts/install-rust.sh` when it has
  one, and `rustup show` for a game made before it (Q3).
- The rule reads `run:` steps only: an action that runs cargo brings its
  own Rust (Q4).

**Out (do not do):**
- Retrying a whole step or job (the ledger's one re-run stays as 2064
  made it). Retrying the one install command is not that.
- A mirror, or a toolchain baked into a runner image.
- Changing 4226's `env:` values.

## Implementation steps

1. Write the retrying install (engine and template), and a test of its
   loop that needs no network (a stub `rustup` on `PATH` that fails
   twice).
2. Put it first in each job that runs cargo or rustup.
3. Add the rule to `crates/xtask/src/workflows/retries.rs` (or a sibling
   module), with fixtures: a job that runs `cargo build` first fails, one
   that runs the install first passes.
4. Remove the `tools/flaky.ron` entry.

## Acceptance criteria

- [x] Every job that runs cargo or rustup installs the pinned toolchain
      through the retrying command first.
- [x] Guard: `check-workflows` fails a job without it, and passes on the
      repository.
- [x] `tools/flaky.ron` has no entry naming 4231.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new `check-workflows` rule, over the repository and fixtures.
- Integration: the install's retry loop against a stub `rustup`.

## Completion notes

What was done:

- `scripts/install-rust.sh`, and its copy in the template's
  `base/scripts/` (a test holds them equal): `rustup toolchain install`
  (or the rustup command given), tried again after 15, 30 and six times
  60 seconds, nine tries over 405 seconds, then `::error::`.
- Every job of `.github/workflows/` and the template's that runs cargo or
  rustup runs it first, in place of its `rustup show` (the `install` job
  of `binaries.yml` gained a step before `cargo binstall`), and every
  other rustup download runs through it: the nightlies (`checks`, `api`,
  `pages`), `fuzz`'s nightly, the minimum Rust, each `target add` and
  `component add`. `setup-linux.sh` installs the pin and the web target
  through it.
- `check-workflows` rule 9 (`crates/xtask/src/workflows/install.rs`).
  Rule 7's word scanner now leaves quoted text out (but a `$(…)` in
  double quotes): `echo "…cargo generate-lockfile…"` and `grep -q 'rust,
  cargo, rustup'` ran no cargo, and read as such made rule 9 fail two
  jobs that run no Rust first.
- `tools/flaky.ron`'s 4231 entry is gone.

Deviations: Q1 to Q4 widen the scope to the class (every rustup download
and `setup-linux.sh`'s install), and narrow the rule to `run:` steps and this
repository's own `cargo-*` actions (`cargo-deny-action` has its own Rust
in its container).
`playtest.yml` keeps one try for a game without the script (Visions of
Shuyi has none until it copies the template's).

Guard: `check-workflows` rule 9 fails a job of the engine's or the
template's workflows whose first `run:` of cargo or rustup comes before
the retried install, and any bare rustup download; `crates/xtask/tests/install_rust.rs`
runs both copies of the script against a stub `rustup` and `sleep`.

No break.

Behaviour: template: a new game's CI installs its Rust through
`scripts/install-rust.sh`, retried over about seven minutes, and its
`setup-linux.sh` installs through it.

Game: nothing to adopt; its `playtest.yml` call keeps working (one try)
and retries once it copies the template's `scripts/install-rust.sh`.

Book: none, no public API changed; the book doesn't describe a game's CI
steps.

Site: none, pages.yml installs its nightly through the retrying script;
how the site is built, checked and published is unchanged.

Skills: none, the skill pack names no CI install step and no problem code
changed.

Coordinated: 4232 (#1051 keeps rule 8; this rule is 9; whichever lands second puts the install before security.yml's local cargo-deny action)
Coordinated: 4202 (#1043 keeps rule 6)
Coordinated: 3385 (adjacent flaky.ron deletions: the second to land keeps both)
Coordinated: 4223 (its own flaky.ron entries only)
Coordinated: 3363 told; no answer

Follow-ups: none
