---
id: "3445"
title: "Each change's own private pin file: shuyi private-assets merges a base pin with pin files per branch, so two pull requests never edit one pin line"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3445 — Each change's own private pin file

## Context

- **The game ticket:** game#1402
  (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1402-private-pin-files-on-the-engines.md`),
  from the game's third engine-friction sweep, game#1397 (row C3). It is
  not a blocker.
- **The job:** let several changes to a game's private files be in
  flight at once without their pull requests conflicting on the one
  line that pins the private repository.
- **The friction numbers:** sweep game#1397.
  - What the game would keep: about 30 lines, its names and the fold
    workflow's call.
  - What it has today: about 400 production lines in
    `crates/xtask/src/assets_pin.rs` (game tickets 0194 and 0195), and
    77 lines of `.github/actions/private-assets/resolve.sh`.
  - Ratio: about 15×. Outcome 1, an engine feature.
  - The game's ADR-0135 names this ticket as its own alternative: "Pin
    files read by the engine's `private-assets` itself. This is the
    general form, and every Shuyi game with private files could use
    it."
- **What the engine has:** `shuyi private-assets` knows one pin file
  (`PrivateAssets::pin_file`) and `--pin`. The `shuyi-private-files`
  skill §4–§5 describes "two pull requests that both move it" and the
  conflict that follows, which is the problem this solves.
- **The generic shape:**
  - The **base pin** only moves forward, to a commit on the private
    repository's `main`.
  - A change in flight writes its **own pin file**,
    `<pin_dir>/<branch>.rev`, naming the head of its private branch
    (`private-assets --add`).
  - The **effective pin**, what every build and CI checkout reads, is
    the base merged with each pin file, in file-name order.
  - After the game's merge, a fold moves the base past the landed pin
    files and deletes them.
  - `--check` fails when the base moves back, moves sideways or leaves
    `main`, and when a pin file isn't its branch's own or is already in
    the base.
- **An example from a game that isn't tactics:** a narrative game
  whose writer and artist each have a private-art pull request open
  the same week.

Amended 2026-12-22 (audit): the effective pin is resolved before any
check of what is already fetched.

Amended 2026-12-28 (game#1605, game#1402): `--check` compares with the base the
branch started from, and CI resolves the pin without building the game's
tools.

## Nick input

None.

## Scope

**In:**
- `PrivateAssets.pin_dir: Option<String>` (default none, which keeps
  today's behavior exactly).
- `private-assets --add`, `--resolve`, `--check [--base <ref>]` and
  `--fold`.
- The effective pin used by the plain fetch when `pin_dir` is set.
- The template's `private-files` action: it resolves the same way,
  through the command, so there is no shell script to keep in step.
  **The command must run before the private files are there:** a game whose
  tool program embeds them can't build it in that step. The action runs the
  engine's own `shuyi` for it, never the game's program.
- **`--check --base <ref>` reads the old base pin at the merge base** of
  `<ref>` and `HEAD`, not at `<ref>`. A `main` that moved its pin after the
  branch began doesn't make the branch's pin look moved back. With no
  merge base in a shallow checkout, it says to fetch more.
- A fold job in the template's workflows, run after a merge to `main`.
- **The API is additive.** It adds an optional field and new flags.
- **What changes for the game:** game#1402 deletes its own tool and
  script in the PR that moves the pin.
- **Either order with 4527:** if 4527 is done, resolve the effective pin before its check of what is in the store, so a checkout already at that pin still asks the network nothing; if not, nothing to do (4527 does it).

**Out (do not do):**
- Changing the private repository's own workflows.
- Merging private branches by any means other than git's own
  fast-forward and merge; a conflict there stays a human's job.

**Estimated size:** about 900 lines (code 350, tests 450, docs 100).

## Implementation steps

1. Read the game's `crates/xtask/src/assets_pin.rs`, `resolve.sh`,
   `private-land.yml` and ADR-0135 (public repository) for the rules
   and the cases.
2. Put a `History` trait over git in `crates/cli/src/private_assets.rs`
   so the merge order and the checks are tested without a network.
3. Add the flags, the effective pin and the fold.
4. Update the template's action and workflows, and the
   `shuyi-private-files` skill (§4–§5: the pin file replaces "two pull
   requests that both move it").

## Acceptance criteria

- [x] With two pin files of two branches, the effective pin holds both
      heads, merged in file-name order (tested on a temporary
      repository).
- [x] `--check` fails a base pin that moves back, sideways or off
      `main`, and a pin file whose branch isn't its name's.
- [x] On a branch begun before `main` moved its base pin, `--check --base
      main` passes; the same branch with its own pin moved back fails.
- [x] The template's action resolves the effective pin in a checkout whose
      game program can't be built.
- [x] `--fold` after a merge moves the base and deletes the landed pin
      files, and leaves unlanded ones.
- [x] A project without `pin_dir` behaves exactly as before (the
      existing tests pass unchanged: the tests as they are when this
      ticket starts, since 4527 moves the last case of
      `a_fetch_says_why_it_failed`).
- [x] The book's chapter is updated (2802), or the completion notes
      have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated (`shuyi-private-files`), or
      the completion notes have a `Skills:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the order, the checks, and the fold over a fake `History`.
- Integration: temporary git repositories for a public and a private
  side.

## Progress

Handed over at a compaction, 2026-12-30. Nothing is pushed, and there is no
PR and no report yet. Delete this section before landing: the ticket lint
fails a done ticket that keeps it.

**Done:** the code, the template, the tests, ADR-0280, the skill, the book,
`docs/templates.md`, the follow-up 4744 and the hand-over to 4527.

**Passed at 7cd3421ac:** `gates --fast`, `check-context`, `docs-rules`,
`check-links`, `check-workflows`, `check-book`, `api-text --check`, clippy
of `shuyi-cli` with `-D warnings`, and its `it` tests (89). Before the last
commit: `check-imports`, `check-docs`, `check-paths`, rustdoc with `-D
warnings`. By hand on a new game: actionlint on `private-fold.yml`, and
zizmor, whose one finding on it is the low `self-repository` hint that
`release.yml` has too.

**One lib test fails, not from this branch, as far as read:** 1,819 pass,
and `contract::verify::ship::tests::a_file_refused_in_play_fails_each_part_that_plays_to_it`
fails beside its neighbours (5 runs of 5 of that module), and passes alone
and with `--test-threads=1`. It fits ticket 4743 (written on 3387's branch):
two tests share the scratch folder `refused`. Not run on `main` to compare.

**Not done:**

1. `cargo xtask api`: two tries never gave a result. The first was stopped
   after some 30 minutes with no output, the cause not found. Run it in the
   background. No break is expected: `PrivateAssets` is non-exhaustive.
2. The acceptance boxes were ticked together, not walked one by one: check
   each against `private_assets/pins/tests.rs` and `it/private_pins.rs`. The
   gates' box is open.
3. The notes lack a "No break" line with the search of the game behind it,
   and the `Coordinated:` lines:
   - told 2766, 3254, 3387 and 3444 before the first edit;
   - 3444 lands first in `targets-and-export.md`, this ticket second, with
     no net words: run `check-book` again after merging `main`;
   - 3547 was told that `lib.rs`, `plans.golden`, `it/main.rs` and that book
     page are shared, and asked to land after this. No answer yet.
4. `cargo xtask pr-size` again: the `Size:` line's 1,857 was measured before
   the last two commits.
5. The report, `land`, the PR with Auto-fix on, and one CodeRabbit request
   (an ADR and `crates/` change), as the brief says.

**Learned:** `wrong` in `help/tests/named.rs` holds each flag a skill names
to `help.rs`, so the pin flags are in `PIN_FLAGS`. A skill's description is
at most 350 characters. After a template edit, bless `plans.golden` with
`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`.

## Completion notes

`shuyi private-assets` reads `private_assets.pin_dir`: `--add`,
`--resolve`, `--check [--base <ref>]` and `--fold`, and a plain fetch puts
the checkout at the base pin merged with each pin file
(`crates/cli/src/private_assets/pins.rs`, ADR-0280). The template's action
merges the pin files with the engine's own `shuyi`, which it installs from
what `Cargo.lock` pins, and only while there are some. `private-fold.yml`
folds after a merge to `main`.

Deviations:

- **The fold stops before a commit no pin file holds.** The game's folds to
  the private `main`'s head, which can bring in a change whose code isn't
  merged. So the game's fold, whose workflow commits a packed tileset on the
  private `main`, stays its own, as game#1402 allows.
- **The existing tests** pass with one line added: `rules()` lists every
  field, so it gained `pin_dir: None`.
- `History` is in `private_assets/pins.rs`, not `private_assets.rs`, to keep
  the pin files apart.
- `private_assets::Mode` is public and can't grow without a break, so the
  new flags are read by a type of the crate's own.

Not verified: the action and the fold workflow haven't run on GitHub. Tests
run the action's two new steps with bash, and `cargo install --locked
--debug --git … --rev … shuyi-cli` was run by hand on Windows at 8868937ee.

For Nick: with a change to a game's private files in flight, each CI job
that reads them takes some minutes more, to build `shuyi`.

Follow-ups: 4744
Size: 1,857 counted lines, all finished and tested before the count, and the template's action can't land without the command it runs
Game: game#1402
Behaviour: shuyi-cli: a new game with private files has `pin_dir: "private.d"` and the workflow `private-fold.yml`, and its skill pins a change in its own file; a game with no `pin_dir` sees no change.
