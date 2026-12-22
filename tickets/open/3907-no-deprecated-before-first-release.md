---
id: "3907"
title: "The first release ships no `#[deprecated]` item: `api-text --check` fails one in a crate never released, and the spelling check says to rename with a `Breaking:` line"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3907 — The first release ships no `#[deprecated]` item, and the spelling check says to rename

## Context

Found by the retro of PRs #720–#830 (2026-12-04).

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§4 (3556, #817) amends ADR-0170 §2: **before the first release a rename
keeps no alias.** A rename is a `Breaking:` line and a `migration`
block, and the old name goes in the same PR. 3556 deleted 3442's UK
aliases and 2226's `english` aliases, and ADR-0195's *Consequences* say
"no item ships deprecated".

**The fix didn't hold as a guard; it lived in prose.** 3556's criterion
was a one-off `git grep -n '#\[deprecated' crates`, and the
`work-ticket` skill got a sentence (`.claude/skills/work-ticket/SKILL.md`,
§3: "a rename keeps no deprecated alias (ADR-0195)"). Nothing fails a
new `#[deprecated]` item. Worse, the one check that reads deprecations
still asks for one:

- `crates/xtask/src/api_text.rs:381` `spellings` skips every
  `#[deprecated]` item (lines 384–386), so a UK name behind
  `#[deprecated]` passes.
- `crates/xtask/src/api_text.rs:402` tells the session that meets a UK
  name: "keep `{name}` one release as a `#[deprecated]` alias
  (ADR-0170)". That is the fix ADR-0195 §4 forbids before the first
  release.
- The module's docs (`api_text.rs:20-23`) and ADR-0170 §4 describe the
  check the same way.

`rg -n 'deprecated' crates/xtask/src` on 2026-12-04 finds no check that
refuses a `#[deprecated]` item; `rg -n '#\[deprecated' crates` finds
none in the code today, so the guard can land with nothing to fix.

The class: any public item marked `#[deprecated]` in an engine crate
that has never been released. A UK spelling is one way in; a rename of
any other kind (2226's `english` was one) is another.

**Last fixed:** 3556 (#817), which removed the aliases and left no
guard. 4248's policy, *Deprecate where a forwarder is cheap*
(`tickets/open/4248-version-policy-security-md-and-the-0-1-promise.md`),
starts with the first release, and this ticket keeps it working
after then.

**Where it runs.** `cargo xtask api-text --check` runs in CI's `api`
job (`.github/workflows/ci.yml`, *Check the other engines' words
against the API*), on the nightly. `spellings` reads the rustdoc
indexes (`crate::rustdoc_index::Index`) it builds there, one per crate
for the host target and its chosen features; the deprecation check
below scans the source instead, so it doesn't depend on either.

**What "released" means.** A crate is released when crates.io has a
version of it that a game can use, not when a tag names it:

- A `vX.Y.Z` tag exists before its publish ends, and a publish can stop
  partway: `docs/releasing.md`'s *A failure* section keeps the stopped
  tag and has the rest published later, or a next patch released.
- Every engine name is already on crates.io as an empty `0.0.0`
  placeholder, held since 2026-10-21 (`docs/decisions.md`). So "on the
  index" alone isn't "released" either.
- `cargo xtask check-publish --index` already reads crates.io's sparse
  index (`crates/xtask/src/publish.rs`: `INDEX`, `index_path`,
  `on_index`, which uses `curl`).

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None.

## Scope

**In:**
- **`deprecations(root, released: &Released) -> Vec<String>`** in
  `crates/xtask/src/api_text.rs`, called from `run`'s `Options::Check`
  beside `spellings`. **It scans source, not rustdoc's index.** The
  index is built for the host target with each crate's chosen features
  (`api::API_CRATES`), so a `#[deprecated]` item behind
  `#[cfg(windows)]`, or behind a feature an entry leaves out
  (`shuyi-app`'s `in-house-sound`, ADR-0075), isn't in it. A scan needs
  no target and no build, so it leaves nothing out:
  - it reads every `.rs` file under the `src/` of each engine crate
    (`api::API_CRATES`, by its manifest's folder) whose release status
    is unreleased;
  - it tokenizes each file with `shuyi_cli::rust_lines`, the lexer
    `check-imports` uses, so a comment or a string doesn't count;
  - it fails each attribute whose path is `deprecated`
    (`#[deprecated]`, `#[deprecated(..)]`), and each `cfg_attr` whose
    attributes hold one (`#[cfg_attr(feature = "x", deprecated)]`);
  - a lint attribute naming the lint (`#[allow(deprecated)]`,
    `#[expect(deprecated)]`) is not one;
  - the message names the file and line: "`{file}:{line}`: `{crate}`
    has no release, so nothing in it is `#[deprecated]`: delete the
    old item, and write a `Breaking:` line with a `migration` block
    (ADR-0195 §4)".

  A released crate's attributes pass (ADR-0170 §2 and 4248's policy
  hold). Release status is per crate: a crate added after the first
  release is unreleased too, and ADR-0195 says "before a crate's first
  release".
- **`Released`**: for each engine crate, released, unreleased or
  unknown, read from crates.io's sparse index, with no git tag:
  - one request a crate, through the module's `Runner`: `curl -sS
    --max-time 10 --retry 2 -w '%{http_code}'` on
    `{INDEX}/{index_path(name)}`;
  - **released**: the index lists any version other than `0.0.0`,
    yanked or not. A yanked version is still in games' lock files
    (`cargo yank` stops only new resolves), so its crate keeps
    ADR-0170's aliases. Each line of the index file is a JSON object
    with `vers`;
  - **unreleased**: a 404, or only the `0.0.0` placeholder;
  - **unknown**: anything else (`curl` fails or times out after its
    retries, another status, a line that doesn't parse).

  **Unknown is never released.** In a pull request's run, an unknown
  crate is not checked: the run says so on stderr and in a line of the
  output, naming the crate and why, and passes. A check that failed
  whenever crates.io was slow would flake CI's `api` job. The scan
  covers the whole source, not the PR's diff, so an item a run missed
  fails the next run that reaches the index, with its file and fix
  named. A local run offline gets the same skip.
- **`--require-index`**: a flag of `api-text --check` that makes an
  unknown crate a failure, never a skip. **The release runs it.**
  `docs/releasing.md`'s *Before a release* list gains a step:
  `cargo xtask api-text --check --require-index` passes at the release
  commit, so no skip in a PR's run can let an item ship. The release
  workflow runs it too.
  - **Either order with 4250:** if 4250 is done, add the step to
    `.github/workflows/release.yml`, after `cargo xtask game-green` and
    before anything is published; if not, nothing to do (4250 adds it).
- **The spelling message** (`api_text.rs:402`) depends on the item's
  crate: unreleased, "rename it to `{us}` and write a `Breaking:` line
  with a `migration` block; before the crate's first release no alias
  is kept (ADR-0195 §4)"; released, today's text. The struct field
  message keeps its text.
- **`spellings` stops skipping deprecated items of an unreleased
  crate**: a UK name behind `#[deprecated]` there is named by both
  checks (the rename and the deprecation).
- **Docs:** the module docs of `api_text.rs` (lines 20–23) say both
  checks. ADR-0195's `Status:` line adds "§4 held by `cargo xtask
  api-text --check` (ticket 3907)", as ADR-0039's names what holds it;
  its decision text is unchanged (the `write-adr` skill).
- **For the game:** nothing changes. No public item changes; the check
  only fails a future PR.

**Out (do not do):**
- The rest of the release workflow (4250). The first release doesn't
  wait for this ticket (`D-2026-12-16.4`).
- After the first release, checking that a deprecated alias is removed
  one release later: 4248's policy, and 2523's `shuyi upgrade`
  migrations, own what happens after a release.
- File keys in the UK spelling (`colour:`): ADR-0170 §3 keeps them.
- Any change to `tools/exhaustive.ron` or `tools/constructors.ron`
  (3901–3904).

## Implementation steps

1. Read `crates/xtask/src/api_text.rs` (`spellings`, `run`),
   `crates/xtask/src/imports.rs` (how it walks files and tokenizes them
   with `shuyi_cli::rust_lines`), `crates/xtask/src/api_text/tests.rs`
   (`spelled`, `index`), `crates/xtask/src/publish.rs` (`INDEX`,
   `index_path`, `on_index`) and `docs/releasing.md`.
2. Write `released(names, runner) -> Released` with the `Runner` the
   module already takes, so the tests give it `curl`'s output. Reuse
   `publish::index_path`.
3. Write the scan and `deprecations`, make `spellings` take the
   `Released`, add `--require-index`, and call both in `run`.
4. Add the step to `docs/releasing.md`'s *Before a release*; update the
   module docs and ADR-0195's `Status:` line.
5. Run `cargo xtask api-text --check` locally (it has nothing to fail
   today) and the gates.

## Acceptance criteria

- [ ] Two crates' test sources (in a temporary folder), each with a
      `#[deprecated]` function, and a `Released` that holds the first
      only: `deprecations` names the second's file and line and
      ADR-0195 §4, and not the first's. With neither released, it
      names both.
- [ ] In an unreleased crate's test source, `deprecations` fails
      `#[cfg(windows)] #[deprecated] pub fn old() {}`, and
      `#[cfg_attr(feature = "in-house-sound", deprecated)]` on an item,
      whatever the host and the features. It passes
      `#[expect(deprecated)]`, and the word `#[deprecated]` in a
      comment or a string.
- [ ] A test index with a `#[deprecated]` item whose name holds a UK
      spelling, its crate unreleased: `spellings` names it, and its
      message says to rename with a `Breaking:` line and keep no alias;
      its crate released, the message is today's and the deprecated
      item passes as today.
- [ ] Through the `Runner`, one crate each:
      - a 404 is unreleased;
      - an index file with only `0.0.0` is unreleased;
      - one with `0.1.0` not yanked is released;
      - one with `0.1.0` yanked and `0.0.0` is released;
      - a `curl` failure, a 503 and a line that doesn't parse are each
        unknown.

      An unknown crate's deprecated item doesn't fail the run, and the
      output names the crate as not checked. With `--require-index`,
      the same run fails, naming the crate.
- [ ] `docs/releasing.md`'s *Before a release* names
      `cargo xtask api-text --check --require-index`.
- [ ] `cargo xtask api-text --check` passes on `main` today.
- [ ] The completion notes' `Guard:` line names `deprecations` and the
      tests above.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `deprecations` for a released and an unreleased crate, through
  a `cfg(windows)` item, a `cfg_attr` and a lint attribute;
  `spellings`' two messages and its deprecated item in an unreleased
  crate; `Released` from each index answer above; an unknown crate
  skipped with its line in the output, and failed with
  `--require-index`.
- Property: none.
- Snapshot / integration: none (CI's `api` job runs the check).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
