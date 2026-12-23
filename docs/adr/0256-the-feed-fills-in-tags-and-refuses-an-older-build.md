# ADR-0256: The change feed fills in a release's tag later, and refuses a build that doesn't follow its last one

- **Status:** Accepted
- **Date:** 2026-12-23
- **Related tickets:** 4514
- **Amends:** ADR-0169 §4 (an earlier entry is written again when a commit of it gets a release's tag; a build out of order writes nothing)
- **Governs:** `crates/xtask/src/changes.rs`, `docs/releasing.md`

## Context

A release is tagged after its commit is on `main`, `main`'s CI is green
and the game has reported green (`docs/releasing.md`). The Pages build of
that push has run by then, and wrote the commit with `tag: null`. ADR-0169
§4 keeps previous entries byte for byte, so the tag never reached the
feed, and `shuyi changes` in a game on a released engine found no commit
for its version (it finds a version by the commit's tag alone).

The same section makes the live site the feed's only store. A re-run of an
older Pages run keeps its commit, so it wrote an entry with no commit
first, its API diff backwards, and `listing.json` went back.

## Decision

1. **Tags are filled in later.** Each build reads every release tag with
   its commit (`git for-each-ref refs/tags`; an annotated tag's commit is
   the one under it) and gives an earlier entry's commit its `tag` when
   that is `null`. Only the entries that change are written again; the
   others stay byte for byte. A build at a commit that has its entry does
   it too. `schema` stays 1.
2. **A release starts a site build** by hand (`gh workflow run
   pages.yml`), since a tag starts none.
3. **A build that doesn't follow the last one writes nothing.** The
   command fails unless `git merge-base <last> <commit>` is `<last>`.
4. **The two files are one build's.** With both there, the newest entry's
   `to` must be `listing.json`'s `commit`. One file missing stays a
   restart (ADR-0169 §4).

## Consequences

- A game on a release finds its pin once the site is built after the tag.
  Until someone starts that build (or the next push to `main`), it can't.
- A re-run of an old Pages run now fails, and says to run Pages on
  `main`'s tip.
- A tag moved or deleted after a build stays in the feed as first written:
  a release's tag is never moved (`docs/releasing.md`).
- An entry given a tag is written again in the current layout.

## Alternatives considered

- **Read tags in `shuyi changes`** (ask GitHub for the tag's commit): a
  second request and a second source for what the feed should hold.
- **Start Pages from `release.yml`**: its job would need `actions: write`.
- **`git merge-base --is-ancestor`**: its "no" is a non-zero exit, which
  the command's `git` reads as a failure.
