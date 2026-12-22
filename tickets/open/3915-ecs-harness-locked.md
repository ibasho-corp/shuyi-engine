---
id: "3915"
title: "The ECS research harness builds with `--locked` in CI's `determinism` job, and only when what it builds changed"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3915 — The ECS research harness builds with `--locked`, and only when needed

## Context

The retro of PRs #720–#830 (2026-12-04) found one step in CI that
resolves dependencies no lock file pins. Ticket 2904 (#776, merged
2026-12-02 as `71764ddf`) left its ECS harness in `research/ecs/`, a
workspace of its own with its own `Cargo.lock`, kept out of the root
workspace (`Cargo.toml:5`, `exclude = ["research/ecs"]`). The
`determinism` job runs it on every code change
(`.github/workflows/ci.yml:1814-1815`):

```yaml
- name: The ECS research harness on wasm32 (ticket 2904; 2705 deletes it)
  run: cargo test --target wasm32-wasip1 --no-fail-fast --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own -- --nocapture
```

Its `cargo test` has no `--locked`, though the harness's lock is checked
into the repository. The comment above it (`ci.yml:1809-1813`) says why: the
harness builds `shuyi-core` and `shuyi-assets` by path
(`research/ecs/Cargo.toml:46,51`), so a PR that changes their
dependencies would make the harness's lock stale.

Without `--locked`, such a PR doesn't fail. Cargo silently resolves new
versions in CI, and the test runs against crates that no lock in the
repository records. Nothing else watches this lock:

- `cargo deny` (the `lint` job) reads the root workspace only;
- Dependabot's cargo entry covers `/` and `/fuzz`
  (`.github/dependabot.yml:26`), not `research/ecs`.

The step also runs on every code PR, about 40 seconds on a warm cache
(run 47240759924, 01:16:21–01:17:01 UTC on 2026-12-04), even when
nothing it builds changed. Today the lock is current: `cargo metadata
--manifest-path research/ecs/Cargo.toml --locked --offline` passes at
`9359ca5b`.

**Either order with 2705:** if 2705 is done, its last commit deleted
`research/ecs/` and this step. Nothing is left to do: close this ticket
with a note naming 2705's PR. If not, do this ticket. 2705's last commit
then also removes the `ecs_research` output this ticket adds, along with
the step.

## Nick input

None.

## Scope

**In:**
- The step runs with `--locked`.
- A new output of the `changes` job, `ecs_research`, classified by
  `ci_classify` in `scripts/ci-changes.sh`, `'true'` unless the event is
  a pull request that changes none of:
  - `research/ecs/**`;
  - `crates/core/**`, `crates/assets/**` and `crates/embed-macros/**`.
    These are the path crates, and `shuyi-assets`' own engine dependencies
    (`crates/assets/Cargo.toml:107,111`).
  - the root `Cargo.toml` and `Cargo.lock`, `rust-toolchain.toml`, and
    `.cargo/config.toml` (Cargo reads it for the step, which runs from
    the root);
  - `ci.yml`, `changes.yml` and `scripts/ci-changes.sh`.

  The step gets `if: needs.changes.outputs.ecs_research == 'true'`. The
  `determinism` job keeps its job-level `if:` on `code`.
- When `--locked` fails because the lock is stale, the step says how to
  fix it: `cargo update --manifest-path research/ecs/Cargo.toml --workspace`,
  and commit `research/ecs/Cargo.lock` in the same PR.
- The comment above the step and `research/ecs/README.md` say the same.

**Out (do not do):**
- Adding `research/ecs` to `cargo deny` or Dependabot: 2705 deletes it.
- Any change to the harness's code or features.
- Deleting the harness: 2705.

## Implementation steps

1. `scripts/ci-changes.sh`, `ci_classify`: set `ecs_research=false`
   first, give it a `case` arm, and name it in the header comment and in
   `ci_touches_code`. `changes.yml` only declares the output (its
   description, the `detect` job's and the `workflow_call` outputs),
   passes it on, sets it true on other events, and treats a reused run as
   it does `trails_server`. Check `crates/assets/Cargo.toml`'s `[dependencies]` again for
   any engine crate added since this ticket was written.
2. `ci.yml:1814-1815`: `--locked`, the step's `if:`, and a `run:` that
   prints the fix line before failing when cargo reports the lock needs
   updating. Rewrite the comment.
3. `research/ecs/README.md`: one paragraph on the lock and when CI builds
   the harness.
4. `gates.rs`'s tests run the classifier
   (`outputs_for`, `crates/xtask/src/gates.rs`). Add a test there
   for the paths of the first Acceptance box.

## Acceptance criteria

- [ ] A PR that changes only `crates/ui/` skips the harness step; one
      that changes `crates/assets/Cargo.toml`, `Cargo.lock`,
      `.cargo/config.toml` or `research/ecs/` runs it (the classifier's
      tests in `gates.rs`).
- [ ] The step runs `cargo test … --locked`, and passes on the PR.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`gates.rs`, through `outputs_for`): `ecs_research` for the
  paths above.
- Integration: the PR's own CI run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
