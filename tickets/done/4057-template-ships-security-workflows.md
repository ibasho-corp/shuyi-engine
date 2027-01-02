---
id: "4057"
title: "A new game gets the supply-chain checks: Dependabot, cargo-deny, typos, zizmor, CodeQL and Scorecard, and one ci-result check to require"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4057 — A new game gets the supply-chain checks and one ci-result check

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), the second game on the
   engine, made with `shuyi new`, which had to copy these workflows by
   hand from the first game. The request is this engine ticket.
2. **The job:** a game made with `shuyi new` is checked for advisories,
   license breaches, typos and unsafe workflows from its first push, and
   a branch rule can require one check that stands for its whole CI.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the template's base
   (`templates/shuyi-default/base/.github/`) has `ci.yml` (one `gates`
   job), `engine-changes.yml`, `export.yml` and `release.yml`, and no
   `dependabot.yml`, no `deny.toml`, no typos, zizmor, CodeQL or
   Scorecard. The engine has all of them (2011: `.github/dependabot.yml`,
   `security.yml`, `codeql.yml`, `scorecard.yml`; its `ci.yml`'s
   `ci-result` job aggregates the jobs into one check). Each game copies
   them by hand today, and drifts. The engine's `dependabot.yml` reaches
   the template's `rust-toolchain.toml` only, not a made game's crates.
5. **An example from another genre:** any game made with `shuyi new`
   that its owner publishes: a platformer, a farming game.

6. **The policy it copies has a hole.** The engine's `deny.toml` says that
   every RustSec advisory fails unless it is ignored there. It sets
   neither `unsound` nor `unmaintained`, and cargo-deny's default for both
   is `workspace`: a crate deeper in the tree passes in silence. One does:
   `Cargo.lock` has rustix 1.1.5, and RUSTSEC-2026-0486 is fixed from
   1.1.6. It is reached only through `tempfile`, which `insta` and
   `shuyi-app`'s tests use, so it ships in no game: a gate that doesn't do
   what its comment says, not a hole in a game. How many findings `all`
   brings isn't known: nobody has run it.

Amended 2026-12-22 (audit): the engine's half of the advisories is the first thing to split off, since it needs nothing of the template, and the other lock files it covers are named.

## Nick input

None.

## Open questions

- Q1 [fact] Which advisory ignores carry over? | default: those for crates a game also pulls | settled by doc: `deny.toml`
- Q2 [technical] A game's `_typos.toml`? | default: a trimmed copy | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] Where does the `templates` job get a lock for `deny`? | default: it generates one already | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Which pins, and does `check-pins` cover the template? | default: the engine's; add the folder | settled by agent: Scope, *Settled by the cold read*
- Q5 [technical] How are CodeQL and Scorecard kept off a private repository? | default: `if:` and `publish_results` | settled by agent: Scope, *Settled by the cold read*
- Q6 [technical] What keeps `ci-result`'s `needs` complete? | default: the template test | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- The template's base gains, each a file a game deletes to turn it
  off (as `engine-changes.yml` says of itself):
  - `.github/dependabot.yml`: weekly `cargo` and `github-actions`
    updates, grouped minor and patch, with a cooldown, like the
    engine's. The engine's git dependency is left to the engine-pin
    path, and the file says so;
  - `deny.toml`: the permissive license list of ADR-0002 §8, `allow-git`
    for the engine's repository only, and no advisory ignores but the
    ones the engine's `deny.toml` keeps for crates a game also pulls
    (each with its reason);
  - `.github/workflows/security.yml`: `cargo deny check` and typos on
    pull requests and pushes, and the weekly advisory check that opens
    one issue, as the engine's does;
  - zizmor over `.github/workflows/` in the same workflow, with a
    `.github/zizmor.yml` if the template's own workflows need one;
  - `.github/workflows/codeql.yml` for `actions` (and Rust, build mode
    none), skipped when the repository is private (code scanning there
    needs a paid plan): `if: ${{ !github.event.repository.private }}`;
  - `.github/workflows/scorecard.yml`, publishing results only for a
    public repository.
- **Every advisory, at any depth.** The engine's `deny.toml` sets
  `unsound = "all"` and `unmaintained = "all"`, and the template's carries
  both. rustix moves to 1.1.6 or later in `Cargo.lock`. Each finding that
  remains is fixed, or ignored with its reason. The engine's file also
  judges each `site/tutorial/*/Cargo.toml` (`ci.yml`) and the fuzz
  workspace (`fuzz.yml`): run the check on those too. `cargo xtask
  check-pins` fails when either file lacks one of the two lines; it reads
  no `deny.toml` today, so this is a new check.
- `ci.yml` gains a `ci-result` job that needs every job of the
  workflow and fails when any failed or was cancelled (a skip by design
  passes), so one required check stands for CI. The template's
  `AGENTS.md` names `ci-result` as the check to require.
- Every action is pinned by its commit with a version comment, as
  `cargo xtask check-pins` requires of the engine's; the engine's
  `dependabot.yml` gains the template's base as a `github-actions`
  directory so the pins move.
- The `templates` job's made game passes actionlint, zizmor and
  `cargo deny check` with the new files.
- The `shuyi-gates` skill and the book's chapter on a game's repository.

- **Settled by the cold read:**
  - A game's `_typos.toml` is a trimmed copy of the engine's, with none of the engine's own words; the typos action is pinned as the engine's.
  - The engine's `templates` job already runs `cargo generate-lockfile` before the made game's gates (3050), so `cargo deny check` has a lock there.
  - The action pins are copied from the engine's workflows, and `check-pins` gains the template's base folder.
  - CodeQL skips a private repository by its `if:`; Scorecard publishes only when the repository is public.
  - The template test compares `ci-result`'s `needs` with every job of `ci.yml`, so a later job can't be left out.

**Out (do not do):**
- Sonar, mutants and the playtest workflows.
- Making a game's branch rule (a person's step in GitHub's settings;
  `shuyi repos` makes the private repository's ruleset only).
- Changing what the engine's own workflows do.

**Estimated size:** about 1,050 lines (YAML and TOML 470, tests 330,
docs 250).

**Split:** past 900 lines, or if `all` brings findings that need work of
their own, split off the engine's half of *Every advisory, at any depth*
into a bug ticket that lands first; here stay the template's two lines and
their check. Past 1,000 lines still, split off CodeQL and Scorecard (the
two code-scanning workflows) too.

## Implementation steps

1. Set `unsound` and `unmaintained` to `all` in the engine's `deny.toml`,
   run the three checks (the workspace, each tutorial step, the fuzz
   workspace), and settle what they find. Decide the split then. Next,
   read the engine's `.github/dependabot.yml`, `deny.toml`,
   `security.yml`, `codeql.yml`, `scorecard.yml` and the `ci-result`
   job in `ci.yml`, and the template's base workflows and its tests
   (`crates/cli/src/template/tests.rs`).
2. Write the game's versions, trimmed of the engine's own paths
   (`changes.yml`'s outputs, the fuzz crate, the site).
3. Add the `ci-result` job and the `AGENTS.md` line.
4. Add the base to the engine's `dependabot.yml` and to `check-pins`.
5. Run the `templates` job's checks locally on a made game, and update
   the skill and the book.

## Acceptance criteria

- [x] A game made with `shuyi new --template blank` has the six files, and its `ci.yml` has a `ci-result` job that needs every other job.
- [x] The made game passes actionlint, zizmor and `cargo deny check` (the `templates` job).
- [x] `ci-result` fails when one needed job fails, and passes when a job is skipped by its `if:` (a test reading the YAML, and a note of one real run in the completion notes).
- [x] CodeQL's job is skipped on a private repository by its `if:`.
- [x] `cargo xtask check-pins` covers the template's new action pins.
- [x] Both `deny.toml` files set `unsound` and `unmaintained` to `all`, `check-pins` fails without either line, `cargo deny check` passes here, for the tutorial's steps and for `fuzz/`, and `Cargo.lock` holds rustix 1.1.6 or later.
- [x] `cargo xtask template-lines --check` passes (no Rust is added to the template).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the template test that reads each new file from a made game and
  checks the `ci-result` job's `needs` lists every job.
- Unit: `check-pins` on a `deny.toml` with each of the two lines missing.
- Integration: the `templates` job's actionlint, zizmor and `cargo deny`
  on the made game.

## Completion notes

**Done.** A game made with `shuyi new` now has `.github/dependabot.yml`,
`deny.toml`, `_typos.toml`, `.github/zizmor.yml`, the `security.yml`,
`codeql.yml` and `scorecard.yml` workflows, the engine's `cargo-deny`
action (a byte-equal copy, which a test holds), and a `ci-result` job in
`ci.yml`. The engine's `deny.toml` judges every unsound and unmaintained
crate, `check-pins` rule 8 holds both lines in both files, and rustix is
1.1.6.

- `all` brought one finding, rustix's RUSTSEC-2026-0486, over the
  workspace, the tutorial's steps, `fuzz/` and the Crew pin's lock. No
  ignore was added.
- The `templates` job's made game passes actionlint, zizmor (1.33.1, the
  version the engine's lint runs) and `cargo deny check`. Run here on
  made games (a grid one by path, a blank one by git revision), all three
  and `typos` passed, with zizmor 1.31.1.
- **One real run of `ci-result`:** the `templates` job runs the made
  game's step with `bash` for a success, a skip, a failure and a
  cancelled need. It first runs on this ticket's pull request: this
  machine has no `jq`, so it was not run here, and no run on a made
  game's own repository was made.

**Deviations.**

- No split: 657 counted lines, and `all` found one bump.
- CodeQL and Scorecard have no weekly schedule: a scheduled run's event
  may not say whether the repository is private. Scorecard's job is skipped
  on a private repository, like CodeQL's, and uploads no artifact: in a
  game, only `export.yml` does.
- `security.yml` is not part of `ci-result`, as the scope asks `ci.yml`'s
  jobs; the `shuyi-gates` skill and the book say so.
- `.github/dependabot.yml` already listed the template's workflows, and
  `check-pins` already read them: nothing to add there.

Nothing in the game must change: a game made before this gets no new file.

Templates: none, the template's format and composer are unchanged: only
files of the built-in template and their tests.

Follow-ups: none
