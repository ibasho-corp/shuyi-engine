# ADR-0256: The change feed fills in a release's tag later, and refuses a build that doesn't follow its last one

- **Status:** Accepted
- **Date:** 2026-12-23
- **Related tickets:** 4514
- **Amends:** ADR-0169 §4 (an earlier entry is written again when a commit of it gets a release's tag; a build out of order writes nothing; a lost listing alone doesn't restart the feed); ADR-0171 §2 (the feed's request has a stall limit, not 30 seconds in all)
- **Governs:** `crates/xtask/src/changes.rs`, `crates/cli/src/contract/changes.rs`, `docs/releasing.md`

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
   command fails unless `git merge-base <last> <commit>` is `<last>`,
   where `<last>` is the newest entry's `to`, or, with no `changes.json`,
   `listing.json`'s `commit`.
4. **A listing that isn't the feed's is left out.** With `listing.json`
   missing, or of another commit than the newest entry's `to`, the entry
   still follows the feed's newest, lists no API diff, says so in its
   `note`, and is not `quiet`. A mismatch also warns. `listing.json` is
   written again, so the next build is whole. A failure here would stop
   every publish of the site, and a run again reads the same two files.
5. **The feed's request has no total limit.** It is given up on after 30
   seconds to connect, or 30 seconds under 1 kB a second
   (`--compressed --connect-timeout 30 --speed-limit 1000 --speed-time
   30`). The file grows with each build, and ADR-0171's 30 seconds in all
   would end a slow but live download. GitHub's compare keeps them.

## Consequences

- A game on a release finds its pin once the site is built after the tag.
  Until someone starts that build (or the next push to `main`), it can't.
- A re-run of an old Pages run fails, and says to run Pages on `main`'s
  tip. This holds for runs whose checkout has this generator: a run from
  before this change uses the old one, and nothing here can stop it.
- A feed that trickles just above 1 kB a second holds `shuyi changes`
  and its MCP tool as long as it lasts.
- Where a listing is left out, that range's API changes are never listed;
  its `Breaking:` and `Behaviour:` lines are.
- A tag moved or deleted after a build stays in the feed as first written:
  a release's tag is never moved (`docs/releasing.md`).
- An entry given a tag is written again in the current layout.

## Alternatives considered

- **Read tags in `shuyi changes`** (ask GitHub for the tag's commit): a
  second request and a second source for what the feed should hold.
- **Start Pages from `release.yml`**: its job would need `actions: write`.
- **`git merge-base --is-ancestor`**: its "no" is a non-zero exit, which
  the command's `git` reads as a failure.
