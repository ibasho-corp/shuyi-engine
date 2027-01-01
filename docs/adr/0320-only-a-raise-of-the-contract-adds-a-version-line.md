# ADR-0320: Only a raise of the contract's version adds a line to `versions.json`

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4701, 2088 (the check against the base)
- **Amends:** ADR-0150 §2 (a change that breaks nothing adds no line) and
  §4 (what CI checks of the lines); ADR-0022 §5 (the fingerprint listed is
  a raise's, not the current schemas')
- **Governs:** `crates/cli/src/contract.rs`, `crates/xtask/src/contract.rs`,
  `crates/cli/tests/it/schemas.rs`, `crates/cli/schemas/versions.json`

## Context

ADR-0150 §2 gave every set of schemas a line in
`crates/cli/schemas/versions.json`: the version, and one fingerprint of all
the schemas together. A test held the last line to the current schemas. So
two pull requests that each add a field to a different operation always
clash on that line, and neither side's line is right after the merge: the
fingerprint has to be made again, and CI run again.

On 2026-12-31 seven open pull requests (#1252, #1255, #1262, #1265, #1274,
#1279, #1289) met there, while their schema files hardly overlap. In the
replayed merges of `crates/xtask/tests/fixtures/conflict-pairs.ron`, 13
pairs conflicted in the file, and in 10 it was the only one.

What the line of an additive change gave:

- **To a client, nothing.** No answer carries the fingerprint. The one
  reader of the file's content is `cargo xtask llms`, which takes the
  highest version from it and copies it to the website.
- **To CI, nothing.** `cargo xtask contract` compares the schemas
  themselves with the base's. Another test compares the files with what the
  types generate.
- **As history, a copy of git's.** Each set of schemas is a commit.

A raise's line does have a use: it makes two breaks that both go from 62 to
63 clash. Without it they merge cleanly, as both write the same number.

## Decision

1. **A line for each raise, and only for a raise.** A change that raises
   `contract::VERSION` appends one line to `versions.json`, with the new
   version and the fingerprint of its schemas (`shuyi schema --out` prints
   it). A change that breaks no client leaves the file alone.
2. **The old lines stay**, in the same form, several for version 62. The
   file is still copied to the website.
3. **The fingerprint tells one raise from another.** It is the one the
   raise was made with; nothing holds it to the schemas of a later commit,
   so an additive change that lands first doesn't make a raise redo its
   line. A fingerprint another line has is refused.
4. **`cargo xtask contract`** (CI's `api` job) compares the lines with the
   base's, beside the version: the base's lines are all there, first and
   unchanged; a raise adds exactly one, of its version; anything else adds
   none.
5. **The schemas' test** (`crates/cli/tests/it/schemas.rs`) holds what needs
   no base: the files are what the types generate, and the last line's
   version is `contract::VERSION`.

When a change is a break, and that it raises the version by exactly one,
stay as ADR-0150 says.

## Consequences

- Two pull requests that change different operations merge one after the
  other with nothing redone. Two that change the same schema file may clash
  in that file; the test fails a merge that isn't what the types generate.
- Two breaks at once clash in `versions.json`. That is meant: the second
  must take the next number.
- A line added out of habit fails the `api` job, which says to take
  `main`'s file.
- The list no longer names every set of schemas since 62. Git does: `git
  log -- crates/cli/schemas`.

## Alternatives considered

- **Delete the file** (ticket 4701 as first written) — two breaks that raise
  to one number would merge in silence, and need a check on `main` after
  the fact. It also takes away a published file and the public
  `contract::VersionLine`, which is a break.
- **A fingerprint for each operation** — each schema file is already its own
  record, and no client asks for its hash.
- **Hold a raise's fingerprint to the current schemas** — every additive
  change that lands before the raise would make it redo its line, and every
  one after it would make the line wrong.
- **Resolve the clash by a merge driver or a bot** — GitHub runs no merge
  driver, and a bot's commit on `main` would still cost a run.
