---
id: "3772"
title: "The engine pins a Shuyi Crew revision as the game pins the engine: a pin file, a CI job that runs it, a watcher Shuyi Crew's releases wake, a ledger of pin moves, and a green status back on the pinned commit"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["3771", "crew#0002"]
nick_input: setup
completed:
---

# 3772 — The engine pins Shuyi Crew

## Context

Nick decided on 2026-12-12 (`docs/decisions.md`, *Shuyi Crew is
required to develop the engine and the game, and optional to use the
engine*) that developing the engine requires Shuyi Crew, at a pinned
version, "the engine needs to pin crew". **From 3771 (done):** ADR-0214
records the rule, `check-siblings` holds only the shipped side, and an
engine ticket may wait on a `crew#` one; this ticket pins it.

The model is the game's pin of the engine:

- **a pin file**, `shuyi-engine.rev` in the game, and `cargo xtask
  engine`, which checks the engine out at it;
- **a watcher**, the game's `.github/workflows/engine-watch.yml`, hourly
  and started by the engine's `notify-dependents.yml` on each push to
  the engine's `main` (with `DEPENDENTS_DISPATCH_TOKEN`, Actions: write
  on the dependents), that files one `engine-pin` issue;
- **a ledger**, the game's `docs/engine/pins.md`, one section per pin
  move with a decision per change, held by `cargo xtask engine-pin
  --check` in its CI;
- **a green status back** (game#1426): the game's CI on `main` sets a
  commit status on the engine commit it pins (`ENGINE_STATUS_TOKEN`,
  Commit statuses: write on the engine, an environment secret only
  `main` may use), and the engine's release waits for it (3551).

Here the engine is the one that pins. A workflow's own `GITHUB_TOKEN`
reaches only its own repository, so the two tokens come back: Shuyi
Crew's release wakes the engine's watcher with a token of Shuyi Crew's
(crew#0006), and the engine's CI tells Shuyi Crew it is green with a
token of the engine's (this ticket). A pin PR opened by a workflow with
`GITHUB_TOKEN` would start no CI, so, as in the game, the watcher files
an issue and a session moves the pin.

Before Shuyi Crew's first release (crew#0005) the pin is a commit of its
`main`; after, a release's tagged commit. A commit pin is a stopgap
(Nick, 2026-12-12, `docs/decisions.md`, *the engine pins Shuyi Crew by
revision until it ships versions*; ADR-0214 §3): once Shuyi Crew ships
versions, 3775 moves the pin to a version in `crates/xtask/Cargo.toml`,
and what this ticket builds around the revision follows it.

## Nick input

**Setup** (Nick's own clicks; an agent never makes a token or changes a
setting). The session writes these steps in its PR body, checked against
GitHub's pages on the day, and checks the result read-only after:

1. At `https://github.com/settings/personal-access-tokens/new`, make a
   fine-grained token: resource owner `ibasho-corp`; *Only select
   repositories*: `ibasho-corp/shuyi-crew` alone; repository permission
   *Commit statuses*: *Read and write*, and nothing else; an expiry of a
   year.
2. At `https://github.com/ibasho-corp/shuyi-engine/settings/environments`,
   *New environment* `crew-status`; under *Deployment branches and
   tags*, *Selected branches* with `main` only; add the environment
   secret `CREW_STATUS_TOKEN` with the token.
3. Before the token expires, make a new one the same way and replace the
   secret.

Until the secret exists, the status job prints a notice and passes, as
`notify-dependents.yml` does without its token.

## Scope

**In:**
- **`shuyi-crew.rev`** at the root: one full commit of
  `ibasho-corp/shuyi-crew` and a newline. Projects that pin the engine
  read it to run the same Shuyi Crew (the game keeps no pin of its own,
  Nick, 2026-12-12), so its path and form are a promise: a change to
  either is a `Breaking:` line, and `docs/crew-pins.md`'s head says so.
- **`cargo xtask crew`**: installs the pinned `shuyi-crew` into
  `target/shuyi-crew/<rev>/` (`cargo install --locked --git
  https://github.com/ibasho-corp/shuyi-crew --rev <rev> --root …
  shuyi-crew`), once per revision, and prints the program's path;
  `--check` says whether the installed one is the pin's. No Cargo edge
  while the pin is a revision (ADR-0214 §3): Shuyi Crew's dependencies
  never enter the engine's lock, and `check-siblings` fails a manifest
  naming its packages.
- **`shuyi-crew.ron`** at the root: the engine's profile, as Shuyi
  Crew's `docs/shuyi-crew-ron.md` gives it, with the commands that exist
  at the pinned revision.
- **CI's `crew` job**, on every PR and on `main`: installs the pin
  (cached by revision) and runs the program against the engine's
  profile: what the pinned revision offers (crew#0002's config check and
  commands at least). Red here is the engine's to fix, by moving the pin
  or the profile. The pin lags Shuyi Crew's head on purpose (Nick,
  2026-12-12: "game on crew v1 engine on crew v50 crew on v100 at
  head"), so this job is also what catches an engine PR that breaks a
  ticket command the pinned Shuyi Crew reads: the PR moves the pin, in
  the same PR, to a Shuyi Crew commit that reads the new version (3770),
  which Shuyi Crew lands first (it may read both while the engine's
  `main` is on the old one).
- **The watcher**, `.github/workflows/crew-watch.yml`: hourly (the
  backstop) and by `workflow_dispatch` with a `crew_sha` input, which
  Shuyi Crew's release workflow sends (crew#0006). With
  `permissions: issues: write, contents: read` and `GITHUB_TOKEN` alone
  (Shuyi Crew is public), it compares Shuyi Crew's newest release, or its
  `main` before the first, with the pin, and keeps one open issue
  labelled `crew-pin` listing the Shuyi Crew PRs between them; it closes
  it when the pin reaches the release.
- **The ledger**, `docs/crew-pins.md`: one section per pin move, newest
  last, headed `## YYYY-MM-DD: <from 8 hex> → <to 8 hex> (N Shuyi Crew
  PRs), #<engine PR>`, a decision per listed PR (`fixed: …`, `adopt →
  NNNN`, `nothing for the engine: <why>`), and a baseline section first.
  `cargo xtask crew-pin --check`, in CI's `tickets` job, fails when the
  last section's `to` isn't the pin, or a row has no decision.
- **The pin PR's form**: a PR titled `Crew pin: <from 8 hex> → <to 8
  hex>`, changing `shuyi-crew.rev`, `shuyi-crew.ron` and
  `docs/crew-pins.md`, and the code a row names. `cargo xtask pr-title`
  and the `tickets` job accept it with no ticket, as they accept a
  `Post:` PR (`tickets/README.md`, *Pull requests*). The `work-ticket`
  skill gains the procedure.
- **The green status back**, a job of `.github/workflows/ci.yml` on
  `main` only, after the others pass, in the `crew-status` environment:
  it sets a commit status `shuyi-engine` (`success`, with a link to the
  run) on the Shuyi Crew commit `shuyi-crew.rev` pins, with
  `CREW_STATUS_TOKEN`, and passes with a notice without it. It is a
  record, not a gate: Shuyi Crew releases without waiting for the
  engine to pin each release (crew#0006), and the statuses say which of
  its releases the engine was green on.
- **The setup docs**: `AGENTS.md`'s *Environment* says `cargo xtask
  crew` once per clone, and `docs/crew-pins.md`'s head says how a pin
  moves.

**Out (do not do):**
- Shuyi Crew's side: its release workflow that starts the watcher with
  its own dispatch token, and its release waiting for this status
  (crew#0006, crew#0005).
- The game's use of Shuyi Crew: it runs the one this file pins at the
  game's engine pin, by a game ticket.
- Any use of Shuyi Crew in a skill step beyond the pin's procedure: the
  restored halves are 3776–3780.
- Anything a game gets from the engine (ADR-0214 §2).
- The pin as a version in `Cargo.toml`: 3775.

**Estimated size:** about 1,100 lines (code 400, tests 300, workflows
200, docs 200).

**Split:** past 1,000 lines, split off the green status back and its
setup into a new ticket.

## Implementation steps

1. `shuyi-crew.rev` at Shuyi Crew's newest release's commit, or at its
   `main` if it has no release yet (*Context*), the ledger's baseline,
   and `shuyi-crew.ron`.
2. `cargo xtask crew` and `crew-pin --check`, with tests.
3. CI's `crew` job, and `crew-pin --check` in the `tickets` job.
4. `crew-watch.yml`; one manual run, its issue linked in the completion
   notes.
5. The `Crew pin:` title in `pr-title` and the `tickets` job.
6. The status job; Nick's setup steps in the PR body.
7. `AGENTS.md`, the `work-ticket` skill's procedure, `docs/README.md`'s
   row for `docs/crew-pins.md`.

## Acceptance criteria

- [ ] `cargo xtask crew` installs the pinned program once, and a second
      run installs nothing; `--check` fails on a stale install.
- [ ] CI's `crew` job runs the pinned program on the engine's profile on
      a PR.
- [ ] `crew-pin --check` fails a ledger whose last `to` isn't the pin,
      and a row with no decision.
- [ ] A manual run of `crew-watch.yml` with a `crew_sha` keeps exactly
      one `crew-pin` issue, and a second run edits it.
- [ ] `cargo xtask pr-title "Crew pin: 1234abcd → 5678ef90"` passes on a
      branch that changes only the pin's files.
- [ ] On `main`, with the secret set, the pinned Shuyi Crew commit
      carries a `shuyi-engine` status (checked read-only after the
      merge); without it, the job passes with a notice.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the ledger's reader (good, stale `to`, a row with no decision,
  no section); the pin file's reader; `crew --check`'s comparison.
- Integration: `cargo xtask crew` against a local bare repository
  standing in for Shuyi Crew's, so the test needs no network.
- The watcher and the status: one run each, by hand, in the completion
  notes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
