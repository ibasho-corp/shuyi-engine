---
id: "4701"
title: "Two PRs that change the tool contract no longer always conflict: only a raise of its version adds a line to `schemas/versions.json`"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["registry:contract-version", "crates/cli/schemas/versions.json", "crates/cli/tests/it/schemas.rs", "crates/xtask/src/contract.rs", "crates/xtask/src/llms.rs"]
---

# 4701 — Only a raise of the contract adds a line to `schemas/versions.json`

## Context

From the audit of 2026-12-22.

Each change of the tool contract's schemas, an added field included,
appends a line to `crates/cli/schemas/versions.json`: the version and one
hash of *all* the schemas
([ADR-0150](../../docs/adr/0150-the-contracts-version-rises-only-on-a-break.md)
§2). A test wants the hash of the current schemas on the last line
(`crates/cli/tests/it/schemas.rs:46-63`). So two PRs that each add a field
to a different operation always meet on that line, and no merge of the two
lines is right: the hash has to be made again.

ADR-0150 knew it ("they still both append a line … and meet there, as
before"). Counted since, in the replayed merges of
`crates/xtask/tests/fixtures/conflict-pairs.ron`:

- 13 pairs of PRs conflicted in this file;
- in 10 of them it was the *only* file that did.

Each costs a merge of `main` by hand, a new hash, a push and another CI run.
45 open tickets name the file.

What the file gives is little. CI compares the real schemas with the base's
(`xtask`'s `contract::check` and `compat`) and passes over this file. 30 of
its lines say version 62. The one other reader of its content is `xtask
llms` (`llms.rs:1599-1609`), which takes the highest version from it and
links it. Git has the history of the schemas themselves.

3564 (done) looked at this race and left it to a ticket that is not in this
repository. 4253 removes the tool that predicted the conflicts, not their
cause.

On 2026-12-31 seven open pull requests met here: #1252, #1255, #1262, #1265,
#1274, #1279 and #1289.

**Changed when worked:** the ticket first deleted the file, and added a
check on `main` for two breaks that raise to one number. The file now stays,
with a line for each raise only. The clash of two raises is that check, and
no published file or public type goes away.

## Nick input

None.

## Scope

**In:**
- **`versions.json` gets a line only when `contract::VERSION` rises.** A
  change that breaks no client leaves it alone. The old lines stay.
- **`cargo xtask contract`** (CI's `api` job) compares the lines with the
  base's: the base's are all there, first and unchanged; a raise adds
  exactly one, of its version, with a fingerprint no other line has; any
  other change adds none.
- **The schemas' test** (`crates/cli/tests/it/schemas.rs`) no longer holds
  the last fingerprint to the current schemas. It still holds the files to
  the types, and the last line to `contract::VERSION`.
- ADR-0320, which amends ADR-0150 and ADR-0022 §5; `docs/contract.md`.
- `cargo xtask llms`' words about the file.
- The open tickets with a clause on this one (4253, 4298), and the one that
  would replace the last line (2188).

**Out (do not do):**
- Which changes are breaks (4298 does it).
- Asking for an up-to-date branch before a merge.
- A field in the answers that names the schema set.
- `registry:contract-version` in `tools/resources.ron`: 4253 does it, with
  the tests it rewrites anyway.

## Implementation steps

1. The rule of the lines in `crates/xtask/src/contract.rs`, with its tests
   in a scratch git repository.
2. The schemas' test, split so that each thing it holds is tested broken.
3. The ADR, the docs, the tickets.

## Acceptance criteria

- [x] Two branches that each add a field to another operation merge one
      after the other with no conflict, and the second passes the check
      against the new `main` with nothing redone (a test that runs git).
- [x] Two branches that each raise the version clash in `versions.json` (the
      same).
- [x] A break with no raise fails, a raise with no line fails, a line with
      no raise fails, and a changed or lost old line fails.
- [x] A schema file that isn't what the types generate fails, one missing
      and one of no operation included.
- [x] `versions.json` is unchanged by this PR, and `llms` still reads the
      version from it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the lines' rule; the schemas' test's two checks, each broken.
- Integration: the two merges above, in a scratch git repository.

## Completion notes

Only a raise of `contract::VERSION` adds a line to `versions.json` now
(ADR-0320). The comparison with the base moved from the schemas' test, which
can't see a base, to `cargo xtask contract`.

**Deviations:**
- The file, `contract::VersionLine` and its public place stay (the Context
  says why), so there is no break and no check on `main`.
- `tools/resources.ron` still calls the contract's registry `Exclusive`.
  Five tests of `tickets conflicts` use it as their example, and 4253
  rewrites them, so it has the change now. No hold on it is trusted
  meanwhile (`tools/conflict-precision.ron`).
- About 45 open tickets still say "add their line to `versions.json`". They
  are not edited here: several are being moved by open pull requests, and a
  line added with no raise fails the `api` job with what to do instead.
  `docs/contract.md`, which most of them cite, has the steps.
- A raise's fingerprint is held to be new, not to be the current schemas'.
  Otherwise an additive change that lands first would make the raise redo
  its line.

**For a pull request open now** that added a version-62 line: take `main`'s
file (`git checkout origin/main -- crates/cli/schemas/versions.json`, after
merging `main`). The schema files stay.

**Searched** the game's repository and Shuyi Crew's for `versions.json` and
`VersionLine`: the game's has neither; Shuyi Crew's names the file in a
document and in test data, and reads it nowhere.

Guard: `two_changes_that_break_nothing_merge_with_no_shared_line`
(`crates/xtask/src/contract.rs`) merges two such changes with git.

Follow-ups: 4750 (not from this work: the heap counter's budget on CI, found
the same day)

Book: none, no operation or public item changed.

Skills: none, no schema changed.

Site: none, one sentence of the schemas' index page changed, not how it is built.

Coordinated: no peers told (the conductor's instruction)
