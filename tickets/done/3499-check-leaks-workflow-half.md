---
id: "3499"
title: "shuyi check-leaks: no workflow job with the private files caches target/ or uploads an artifact not allowed"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3443"]
nick_input: none
completed: 2026-11-29
---

# 3499 — check-leaks' workflow half

## Context

- **Split off 3443** at its **Split:** point (past 900 lines, the
  workflow half with its reader and allow list goes to a new ticket).
  3443 made `shuyi check-leaks`, which fails on a tracked file quoting a
  line of the private scripts or a row of the private maps. This ticket
  adds the check's second half, on the workflows.
- **The game ticket:** game#1400
  (`github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1400-the-leak-check-on-the-engines.md`),
  from the game's engine-friction sweep game#1397 (row C1). The game's
  388-line `crates/xtask/src/workflow_guard.rs`, compiled for its tests
  only, is what this replaces. The game ticket is not a blocker.
- **The rule:** the `shuyi-private-files` skill's §6. A job that checks
  the private files out builds with them, so its builds embed them, and
  a fork's pull request can restore its base branch's caches and
  download any artifact of a public repository.
- **Today:** the engine's template test
  (`crates/cli/src/contract/new/tests.rs`, `private_files_leaks`) holds
  the template's own workflows to this rule, with `serde_norway`; no
  command holds a game's workflows to it.
- **The game's numbers (game 0198, game PR 917):** its `ci.yml` has a
  `deps-cache` job without the private checkout that saves the
  dependencies' `target/`, and its `test` and `bench` jobs restore it
  with `save-if: false`. That passes. An expression in `save-if` (`${{
  github.ref == 'refs/heads/main' }}`) doesn't, since it may be true; nor
  does `cache-workspace-crates: "false"` with `cache-all-crates:
  "false"`, which still saves `target/` and leans on rust-cache's
  cleaning, which misses folders such as `target/playdate/` and
  `target/doc/` (game ticket 0171).
- **The work is written:** the branch `t3499-check-leaks-workflow-half`
  (local to the session that split 3443, commit `00725810`) holds
  3443's code before the split, both halves, with this half's tests.
  Start from 3443's merged `main` and bring this half back from it, or
  write it again from this ticket.
- **An example from a game that isn't tactics:** a visual novel kept
  public for its code, its script private, whose release workflow
  uploads its packages: the allow list names them, and a CI job that
  caches its `target/` while building with the script fails.

## Nick input

None.

## Scope

**In:**
- `check-leaks` (`crates/cli/src/check_leaks.rs`) also reads every
  `.github/workflows/*.yml` (and `*.yaml`) of the project with
  `serde_norway`, and fails a job with a step whose `uses:` is the
  private files' action and a step that:
  - uses `Swatinem/rust-cache` without `cache-targets: false` or
    `save-if: false`;
  - caches a `target` folder with another cache step (`actions/cache`,
    `actions/cache/save`; `actions/cache/restore` saves nothing);
  - uploads an artifact (`actions/upload-artifact`,
    `actions/upload-pages-artifact`) the allow list doesn't name.
- `false` is the literal (a YAML boolean or the string), or the
  template's guard `${{ hashFiles('<the action>/action.yml') == '' }}`,
  false wherever the action is. A step whose `if:` holds that guard
  joined by `&&` (no `||`) never runs, and passes.
- Two new fields of `private_assets.leaks` (`Leaks`, already
  `#[non_exhaustive]` and defaulted; additive):
  - `uploads`: the allowed uploads, each `(workflow, job, artifact)`, a
    new `AllowedUpload` (plain, kind 1: listed in `tools/exhaustive.ron`).
    `artifact` is the step's `name:` or one of its `path:` lines, as
    written;
  - `action`: the private files' action as a step's `uses:` names it,
    default `./.github/actions/private-files` (the game's is
    `./.github/actions/private-assets`).
- The template's `private-files/shuyi.ron` allows its release's package
  (`export.yml`, job `export`, `package-${{ inputs.target }}`), and a
  test holds the template's workflows to the check with its rules.
- Each problem names the workflow, the job, the step's number and name.
- The skill's §6, the template's `private-files/AGENTS.md` and the book's
  quick start say the check reads the workflows too.

**Out (do not do):**
- The triggers (`pull_request_target`, `workflow_run`) and reusable
  workflows that pass the key: the template test checks those, and a
  called local workflow is read as its own file.
- Quoting what a step uploads, or reading its files.

**Estimated size:** about 650 lines (code 250, tests 350, docs 50).

## Implementation steps

1. Add `uploads` and `action` to `Leaks` (`crates/cli/src/project.rs`),
   and `AllowedUpload`; list it in `tools/exhaustive.ron` (plain).
2. In `crates/cli/src/check_leaks.rs`: `check_workflow(file, text,
   rules)` and `workflows(root, rules)`, then run them in `run` after
   the quotes, printing the count and each problem.
3. The template's `private-files/shuyi.ron` gets its allowed upload;
   refresh `crates/cli/src/template/plans.golden`
   (`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`).
4. Docs: the skill's §6, the template's `AGENTS.md`, the quick start.

## Acceptance criteria

- [x] A workflow job with the private files' action and a
      `Swatinem/rust-cache` step without `cache-targets: false` fails.
      The same job with it passes, with `save-if: false` instead passes,
      with `save-if` set to an expression or `true` fails, and an allowed
      upload passes.
- [x] `cache-workspace-crates: "false"` with `cache-all-crates: "false"`
      fails; the template's `hashFiles` guard passes.
- [x] The template's workflows pass with its `private-files/shuyi.ron`'s
      rules, and its export's two uploads fail without them.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated (`shuyi-private-files` §6), or the completion notes have a `Skills:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the rust-cache rules, another cache of `target`, an upload
  allowed by name, by path and not elsewhere, a step that never runs,
  the action from the rules, a workflow that isn't YAML, the template's
  workflows. Port the game's `workflow_guard.rs` cases.
- Integration (`crates/cli/tests/it/leaks.rs`): a job with the private
  files caching `target/` fails through the binary, and passes with
  `save-if: false`.

## Completion notes

`shuyi check-leaks` reads the workflows too
(`crates/cli/src/check_leaks.rs`): every `.github/workflows/*.yml` and
`*.yaml`, with `serde_norway`. A job with a step that uses
`private_assets.leaks.action` fails on a step that caches `target/`
(`Swatinem/rust-cache` without `cache-targets` or `save-if` false;
`actions/cache` or `actions/cache/save` with a `target` path) or uploads
an artifact (`actions/upload-artifact`, `actions/upload-pages-artifact`)
that `leaks.uploads` doesn't allow by its `name:` or a `path:` line.
`false` is the literal or the template's `hashFiles` guard, and a step
whose `if:` holds the guard with `&&` (no `||`) never runs. Each problem
names the workflow, the job, the step's number and its name. The summary
counts the workflows and the jobs with the private files.

`Leaks` gets `uploads` (a new `AllowedUpload`, plain, in
`tools/exhaustive.ron`) and `action`. The template's
`private-files/shuyi.ron` allows its export's package, and a unit test
holds the template's workflows to its rules (both export uploads fail
without them). The code was brought back from the local branch
`t3499-check-leaks-workflow-half` (commit `00725810`) onto 3443's merged
`main`.

**Deviations:**

- **`actions/upload-pages-artifact` is read.** The branch's code matched
  `upload-artifact` as a substring of the action's name, which a pages
  upload doesn't contain. Both are matched by name now, and an action's
  name is compared without its case, as GitHub does.
- **The summary counts the jobs with the private files**
  (`1 workflow(s), 1 job(s) with the private files
  (./.github/actions/private-files)`). The game's action is
  `private-assets`. Until a game sets `leaks.action`, the check finds
  none of its jobs, and the count shows that instead of a silent pass.
  `workflows` returns that count in a new `Workflows` type
  (`#[non_exhaustive]`).
- **Every upload of a job with the private files fails unless allowed.**
  This is the ticket's rule, and stricter than the game's guard, which
  failed only paths under `target/` and `dist/`. Its other uploads (test
  reports, `mutants.out`) must be listed too. The message and the skill
  say to allow only a release's package or a report that holds no build.
- **The game's `cache-all-crates: "true"` case is not ported.** Its guard
  failed that input beside `cache-targets: false`. That input only
  changes what rust-cache keeps of `target/`, and `target/` isn't cached
  at all with `cache-targets: false` or saved with `save-if: false`. The
  ticket's rules pass it. Every other case of `workflow_guard.rs` is
  ported (`the_games_rust_cache_cases`,
  `every_upload_of_a_job_with_the_private_files_fails_unless_allowed`).

- **`shuyi-assets`'s docs.rs list names `fuzz`** (`crates/assets/Cargo.toml`).
  `main` failed xtask's docs.rs tests after 2020 (#685) and 2872 (#702)
  merged side by side. This PR's CI needed the fix, and open PRs 709 and
  710 carry the same line, so all three merge without conflict.

**Checked against the game's workflows** (the 17 files of its
`.github/workflows/` on 2026-11-29, with `action:
"./.github/actions/private-assets"` and the four `ALLOWED_UPLOADS` of its
`workflow_guard.rs` as `uploads`): no cache problem, and its `deps-cache`
job's `target/` restored with `save-if: false` by `test` and `bench`
passes. 9 uploads fail that its guard passed: `ci.yml` (`clippy`,
`test`), `mutants.yml` (`pr` twice, `weekly`), `playtest.yml` (`detect`,
`play` twice), `proptest-explore.yml` (`explore`). game#1400 lists each
that holds no build in `uploads`, or stops uploading it.

Follow-ups: none

Game: game#1400 (its `shuyi.ron` sets `leaks.action:
"./.github/actions/private-assets"` and `uploads`: the four of
`workflow_guard::ALLOWED_UPLOADS`, by path, and the 9 uploads above that
hold no build; then it deletes `workflow_guard.rs`).

No break: `Leaks` is `#[non_exhaustive]` and its two new fields have
defaults; `AllowedUpload`, `Workflows`, `check_workflow`, `workflows` and
`WORKFLOWS` are new. Searched: `gh search code --repo
Zafnok/visions-of-shuyi 'check-leaks'` (the game runs its own `cargo
xtask check-leaks`, not the engine's) and `'AllowedUpload'` (no hit).

Behaviour: shuyi-cli: `check-leaks` fails a project with private files
whose workflow job uses the private files' action and caches `target/`
or uploads an artifact `leaks.uploads` doesn't allow, and fails on a
workflow that isn't YAML. It prints a second summary line, for the
workflows.

Book: the quick start's private-files paragraph says the check reads the
workflows.

Skills: `shuyi-private-files` §6 says what the workflow half fails and
shows `uploads`; `shuyi-gates` names it.
