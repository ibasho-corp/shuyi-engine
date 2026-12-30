# ADR-0281: A pull request's mutation outcome list is saved off the default branch, the one cache that is

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3547
- **Amends:** ADR-0207 §2 (one save of a few KB is exempt from the default-branch condition)
- **Governs:** `crates/xtask/src/workflows.rs`, `.github/workflows/mutants.yml`,
  `.github/mutants-outcomes.py`

## Context

The mutants workflow is now one a game calls (ticket 3547). A caller with
`outcome-cache` leaves out the mutants an earlier push of the pull request
caught, as the game's own workflow did. What an earlier push caught has to
reach the next one, and a pull request's run can restore only its own ref's
caches and the default branch's. No run of the default branch knows a pull
request's mutants.

ADR-0207 saves caches from the default branch only, because pull requests'
`rust-cache` copies of hundreds of MB evicted `main`'s out of GitHub's 10 GB.
The outcome list is one line of 64 characters a mutant.

## Decision

1. `actions/cache/save` with `path: mutants-outcomes` and a `key:` that starts
   `mutants-outcomes-` may run on any ref. `check-workflows` passes exactly that
   pair; every other save keeps ADR-0207's condition.
2. The list holds keys only, hashes of public source text: no log and no
   `mutants.out`, which can quote a game's private files (ADR-0130).
3. A key names no line number of its file (`.github/mutants-outcomes.py`), so
   a mutant stays caught when lines above it move and comes back when its
   function changes. A change elsewhere, a test removed included, doesn't
   bring it back.

## Consequences

- A game's next push tries only what the last one didn't catch.
- A mutant whose test a later push of the same pull request removes stays
  counted as caught until its function changes.
- A second cache kept off the default branch needs a new ADR.

## Alternatives considered

- **Artifacts, downloaded from the earlier run:** the workflow would need
  `actions: read`, which every caller would have to grant, or its run fails
  to start.
- **Line-numbered names, `cargo mutants --iterate` alone** (what the game
  had): a blank line above a caught mutant brings it back.
- **Trimming the list to the files a merge of `main` changed:** the key
  already brings back a changed function, and a file-wide trim brings back
  unchanged ones.
