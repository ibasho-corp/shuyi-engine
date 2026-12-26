---
id: "4701"
title: "Two PRs that change the tool contract no longer always conflict: `schemas/versions.json` goes"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["registry:contract-version", "crates/cli/schemas/versions.json", "crates/cli/tests/it/schemas.rs", "crates/xtask/src/contract.rs", "crates/xtask/src/llms.rs"]
---

# 4701 — `schemas/versions.json` goes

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

## Nick input

None.

## Scope

**In:**
- **Gone:** `versions.json`; `contract::VersionLine` (public in `shuyi-cli`
  and listed in `tools/exhaustive.ron`, so a `Breaking:` line with its
  block); the test `each_set_of_schemas_has_its_line`; `VERSIONS` in
  `crates/xtask/src/contract.rs`; the line in `_typos.toml`.
- **Kept:** `contract::VERSION` and its rule; `contract::fingerprint`, which
  `shuyi schema --out` prints; and
  `the_checked_in_schemas_are_what_the_types_generate`, which fails a merge
  whose schemas are not the merged types'.
- **`xtask llms`** reads the version with `contract::version_in`, and the
  index links the folder's git history in place of the file.
- **The lost check, replaced.** Today the conflict makes the second of two
  breaking PRs merge `main` and raise again. Without it, two PRs that both
  go from 62 to 63 can merge, if the second's CI ran before the first
  landed. So the push to `main` compares its schemas with its first
  parent's, by the same `contract::check`. A break with no raise fails that
  run and says to raise `VERSION` in a new PR.
- **`tools/resources.ron`:** `registry:contract-version` becomes
  `Ordinary(125)`, with the paths `contract.rs` and `docs/contract.md`.
  125 permille over 8 pairs is `contract.rs`' measured rate
  (`tools/conflict-weights.ron:34`). Its comment says so.
- An ADR that amends ADR-0150 §2 and ADR-0022 §5: the number is the promise,
  and git is the list of schema sets.
- `docs/contract.md`: *The schemas*, and steps 4 and 5 of *Changing an input
  or an answer*. The messages of `compare` and of the schemas' test. The
  comments in `api.rs:16` and `:576` that cite ADR-0151 for the contract's
  rule, which is ADR-0150's.
- **The open tickets that name the file:** take the words out, in this PR,
  with one mechanical edit each (`git grep -l 'versions\.json' --
  tickets/open`). A ticket that says to *replace* the last line (2188) says
  to write the schemas again.
- **Either order with 4253:** if 4253 is done, the fixture and the weights
  are gone and only `tools/resources.ron` changes; if not, change the seeded
  kind, and leave the fixture, which is history.
- **Either order with 4298:** if 4298 is done, keep its messages and take
  the file's name out of them; if not, nothing to do (4298 compares without
  the file).

**Out (do not do):**
- Which changes are breaks (4298 does it).
- Asking for an up-to-date branch before a merge: `main` keeps no required
  check.
- A field in the answers that names the schema set.

## Implementation steps

1. Delete the file, the type and the test, and follow the compiler.
2. `llms.rs`, its tests, and the tests of `api`, `conflicts` and
   `footprint` that use the file as an example.
3. The check on `main`: a step in the job of `ci.yml` that already has
   `xtask` built on a push, with `--base HEAD^1`.
4. The ADR, the docs, `resources.ron`, then the tickets.
5. Prove it: in a scratch clone, two branches that each add a field to
   another operation. Merge both, and run the schemas' test.

## Acceptance criteria

- [ ] Step 5's merge has no conflict, and the schemas' test passes on it. The
      notes show the commands.
- [ ] The same with one operation changed twice: git merges it or not, and
      when the merged file isn't what the types generate, the test fails.
- [ ] A push to `main` whose schemas break the parent's with the same
      `VERSION` fails, naming the break (a test of `check`, and the step
      read by `check-workflows`).
- [ ] `git grep 'versions\.json'` finds only ADRs, research, done tickets
      and, if 4253 isn't done, the fixture it deletes.
- [ ] `llms`' index names version 62 and its links work (`check-links`).
- [ ] The `Breaking:` line has its block, and the notes say what a search of
      the game and of Shuyi Crew for `versions.json` and `VersionLine`
      found.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `llms`' version from `contract.rs`; `check` against a parent with
  the same version and a break.
- The schemas' test, unchanged but for its message.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
