---
id: "4244"
title: "changes.yml's header names the scripts that are macos paths"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4244 — changes.yml's header names the scripts that are macos paths

## Context

4243 (done) made `scripts/install-rust.sh`, `scripts/install-tool.sh`
and `scripts/sha256.sh` `macos` paths of the classifier
(`scripts/ci-changes.sh`'s `ci_classify`), so a pull request that
changes a script the `test` job's macOS leg runs starts that leg. The
header of `.github/workflows/changes.yml`, which says why each path is
where it is, still lists the `macos` paths without them.

4243 left the header alone on purpose: a change to `changes.yml` is a
`sound` path, and a pull request that starts the sound gates gives its
one macOS runner to them (ci.yml's `test` job, ticket 4202), so 4243's
own pull request would not have run the macOS `test` leg it fixed.

## Nick input

None.

## Scope

**In:**
- The `macos` paragraph of `.github/workflows/changes.yml`'s header
  names the three scripts and why (a break in one fails the macOS leg
  alone; 4243).

**Out (do not do):**
- Any change to the path rules themselves, or to `ci.yml`.

## Implementation steps

1. In `.github/workflows/changes.yml`'s header, in the paragraph that
   starts "`macos` is narrower (ticket 4202", add after "or `ci.yml`":
   the scripts the macOS leg runs before its tests
   (`scripts/install-rust.sh`, `scripts/install-tool.sh`,
   `scripts/sha256.sh`, ticket 4243), which xtask's test
   `the_scripts_the_macos_leg_runs_are_macos_paths` holds to the `test`
   job's steps.

## Acceptance criteria

- [ ] The header's `macos` paragraph names each script of the `macos`
      rule in `scripts/ci-changes.sh`.
- [ ] `cargo xtask check-workflows` and `gates --fast` pass locally.

## Tests required

- None new: a comment. `the_scripts_the_macos_leg_runs_are_macos_paths`
  (4243) holds the rule itself.

## Completion notes

*(Filled in by the session that completes the ticket.)*
