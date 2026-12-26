---
id: "4217"
title: "A new game asks for the engine's minimum Rust, not its pin, and CI builds one on it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3511"]
nick_input: none
completed:
---

# 4217 — A new game asks for the engine's minimum Rust, not its pin, and CI builds one on it

## Context

An outside reviewer on 2026-12-16 couldn't build the engine: "it needs Rust
1.100 exactly". The engine's own release smoke test hit the same wall
(`evals/smoke/91fefa9b.md`, *Setup*, miss 1, now in 3747). 3511 (done) lowered
the engine's published minimum, the root `rust-version`, to 1.98 below the
pin and added CI's `msrv` job (ADR-0238). But its policy point 5 keeps the templates' `rust-version`
equal to the pin. So every game `shuyi new` makes still says, today:

- `templates/shuyi-default/base/rust-toolchain.toml`: `channel = "1.100.0"`,
  the Rust the game's checks run on;
- `templates/shuyi-default/base/Cargo.toml.tmpl:9`: `rust-version =
  "1.100"`, which cargo enforces: "requires rustc 1.100 or newer".

A game's `rust-version` is the floor cargo holds it to. A distribution's
Rust, a studio's CI image, an offline machine, or `cargo +stable` on a Rust
a few weeks old all fail on a game whose code and engine would build. And
whenever the engine's pin moves, a game moving its engine has to move its
Rust as well (2523, *The game's Rust moves with the engine*), though the
engine doesn't need it.

The fix keeps the pin where it does its job. The game's
`rust-toolchain.toml` still names the exact Rust its clippy and fmt run on,
so its lints don't change under it. Its `rust-version` becomes the engine's
minimum. The class is "a shipped manifest asks for more Rust than the code
needs". The guard is `cargo xtask check-toolchain` holding the templates'
`rust-version` to the root's, plus the `msrv` job building a fresh game on
that Rust.

## Nick input

None. Which Rust the engine and its games ask for is technical (the
`bump-rust` skill, *Who and when*; 3511).

## Scope

**In:**
- `crates/xtask/src/toolchain.rs`: a template's `[workspace.package]
  rust-version` must equal the root's `rust-version`, no longer the pin's
  `X.Y`. A template's `rust-toolchain.toml` channel still equals the pin
  (`template_channel`, unchanged). The message for a wrong template value
  names the root's value and this ticket. The module's doc comment lists
  the rules as they now are.
- `templates/shuyi-default/base/Cargo.toml.tmpl`: `rust-version` set to
  the root's. A comment above it says that this is the oldest Rust the game
  builds on, and that `rust-toolchain.toml` names the one its checks run
  on.
- `templates/shuyi-default/base/rust-toolchain.toml`: its comment says the
  same from the other side, and that `cargo +<version> build` builds the
  game on any Rust from its `rust-version` up.
- The `msrv` CI job (3511's, `.github/workflows/ci.yml`): after its
  workspace check, it makes a `blank` game and a `grid` game against the
  checkout, as the `templates` job does (`cargo run -q -p shuyi-cli
  --locked -- new "$RUNNER_TEMP/<name>" --template <t> --engine-path
  "$GITHUB_WORKSPACE" --no-input --no-github`). It runs `cargo +"$MSRV"
  check --workspace` in each, with the Rust read from the root
  `Cargo.toml` as the job already reads it. The `templates` job keeps
  running the games' clippy and tests on the pin.
- The `bump-rust` skill: step 1 no longer moves the templates'
  `rust-version`. *What `rust-version` promises* says that the templates
  follow the root.
- For game makers: where 3511 wrote the oldest Rust the engine needs (the
  docs map's place for what a game needs to build), one sentence that a
  game asks for the same Rust, and that its pin is for its checks.
- **From 3747 (done):** `shuyi doctor` compares the `rustc` it reads, in a
  game the pinned one, with the `rust-version` of the `shuyi` it was built
  from, which is the engine's minimum and so the game's `rust-version`. Its
  tests compute their versions from that value: nothing to change here.
- **Either order with 2523:** if 2523 is done, its skill's *the game's
  Rust* step raises a game's `rust-version` only when the new engine's root
  `rust-version` is above it. If not, its ticket carries that clause.

**Out (do not do):**
- Moving the pin, or the root `rust-version` (3511, `bump-rust`).
- Dropping or loosening the game's `rust-toolchain.toml` pin.
- The game repository's own Rust (it builds on its own
  `rust-toolchain.toml`).
- Doctor's check itself (3747).

## Implementation steps

1. Read 3511's ADR (the Rust policy) and `crates/xtask/src/toolchain.rs`.
2. Change the template rule in `workspace_rust_version` (or split it, as
   3511 split the root's): templates against the root's value. Update the
   tests below.
3. Set the template's `rust-version` and write the two comments.
4. Add the game steps to the `msrv` job. Pass the Rust through `env`,
   never an inline `${{ }}`, so zizmor passes.
5. Edit the `bump-rust` skill and run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.
6. Write the sentence for game makers where the docs map says.
7. Run `cargo xtask check-toolchain`, `cargo test -p xtask toolchain`, and
   the fast gates.

## Acceptance criteria

- [ ] A new game's `rust-version` equals the engine's root `rust-version`,
      and its `rust-toolchain.toml` channel equals the engine's pin.
- [ ] `cargo xtask check-toolchain` fails a template whose `rust-version`
      differs from the root's, above or below, naming the root's value.
- [ ] CI's `msrv` job checks a new `blank` game and a new `grid` game on
      exactly the root `rust-version`, and passes on this PR.
- [ ] Editing the root `rust-version` changes the Rust the job checks the
      games on, with no other edit.
- [ ] `bump-rust` no longer moves the templates' `rust-version`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`toolchain.rs`): a template whose `rust-version` equals a root
  below the pin passes; a template equal to the pin while the root is below
  it fails and names the root's value; a template above the root fails; a
  template's channel that differs from the pin still fails
  (`a_template_channel_that_differs_fails_naming_that_file_only` stays).
  `the_real_repository_passes` passes on the new values.
- Integration: the `msrv` job's two games on this PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to 4217)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
