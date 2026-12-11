# ADR-0169: The change feed: a pull on the site, an entry per build of first-parent commits, the live site its store

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 3455; 3456 (a game reads the feed), 2523 (the
  `shuyi-upgrade` skill reads it through 3456)
- **Extends:** ADR-0038 §6 (who reads the `Breaking:` lines: any game,
  through the feed; ADR-0045 stays for Nick's own repositories; the change
  feed carries the lines to every game); ADR-0108 (who reads the
  `Behaviour:` lines, the same way; the change feed carries the lines to
  every game)
- **Governs:** `crates/xtask/src/changes.rs`, `docs/change-feed.md`,
  `.github/workflows/changes.yml`, `.github/workflows/pages.yml`,
  `site/fetch-changes.sh`

## Context

Games other than Visions of Shuyi need to hear what changed in the
engine, and their agents need it as signatures and behaviours, to search
a game's code and edit it. Nick (2026-11-28): other people won't hand
the engine a token for their repositories.

What there was:

- ADR-0045's push: `notify-dependents.yml` starts each watcher listed in
  `DEPENDENT_WORKFLOWS` with a token that has Actions: write on that
  repository. It works only where we hold such a token.
- The lines a game reads, under each ticket's completion notes:
  `Breaking:` (ADR-0038 §6), `Behaviour:` (ADR-0108) and `migration`
  blocks (`tickets/README.md`, *Breaking changes*).
- `cargo xtask changelog` (2804): prose for people, grouped by release
  tag, or by month before the first. Every game today follows `main` by
  commit (no release yet, 2005), and can't tell which entries are past
  its pin.
- The API's signatures: CI's `api` job diffs each PR's
  `cargo-public-api --simplified` listing and shows it in the job
  summary only; the Pages build writes each crate's listing to
  `/api/<crate>.txt` (3413), and the next deploy replaces it.
- The Pages workflow runs on every push to `main`, one at a time; a
  queued run waiting behind another is cancelled by the next push, and
  a failed run leaves the last site up.

## Decision

1. **The feed is the engine's one public channel to dependents, and a
   pull.** It is published on the website at `changes/`, read with no
   account and no token: `changes.json` (every entry, every field),
   `index.md` (for agents, cut to `INDEX_BUDGET_BYTES`, 200 000 bytes,
   newest kept), both linked from `llms.txt` under *Changes*.
   `docs/change-feed.md` is the format's home. An Atom feed of it for
   people, linked from News, is ticket 3460's.
2. **An entry is a range of first-parent commits**, from the last
   build's commit (exclusive) to this build's (inclusive), read with one
   `git log --first-parent <from>..<to>`. Every commit of the range is
   listed with its sha, so a game finds its pin's entry by the sha alone.
   A build that failed, or a run cancelled in the queue, makes the next
   entry wider; nothing is lost. A build at a commit that has its entry
   already adds none.
3. **What an entry holds**: the commits; the public API's listing
   lines removed, added and `changed` (one removed and one added line of
   the same path, which `api_text::listed_path` reads, with a generic's
   parameters left out; a path with several lines on a side is never
   paired) since the last build's listings; and the `Breaking:` and
   `Behaviour:` lines and `migration` blocks of the commits' tickets, read
   with the same readers the changelog uses (`tickets::breaking_lines`,
   `tickets::behaviour_lines`, `changelog::migrations`). A line that says
   there is nothing (`Breaking: none, …`) is left out. `quiet` marks an
   entry with none of these.
4. **The live site is the feed's store.** `pages.yml` fetches the live
   `changes/changes.json` and `changes/listing.json`
   (`site/fetch-changes.sh`): a 404 is a file not there yet, any other
   failure fails the build, since a feed that lost its history is worse
   than a late one. `cargo xtask changes` writes the new entry first, then
   the previous entries byte for byte (kept as raw JSON), and
   `listing.json` (this build's commit and listings) for the next build.
   A store that is lost (a 404 on both) restarts the feed with a first
   entry: `from: null`, no API diff, and the note "The feed starts here:
   earlier changes are in the changelog". The changelog keeps everything
   before; the feed's history is not rebuilt from old commits.
5. **`changes.json` has a `schema`**, 1 now. A previous file of another
   schema fails the command: the PR that changes the shape moves the
   feed too.

## Consequences

- Any game, or its agent, reads what is past its pin with one HTTP GET;
  3456 makes a game do it by itself, and 2523's skill reads it.
- The `Breaking:` and `Behaviour:` lines now reach every game, not only
  the game's pin review: a missing line is missed by every dependent.
  The `api` diff in the feed shows an unannounced signature change even
  so.
- The feed's history lives only on the deployed site. A Pages outage at
  build time fails the build rather than restarting the feed; a deleted
  site restarts it.
- `cargo-semver-checks` findings are not in the feed (they need the
  previous tree built); the `Breaking:` lines, checked by the `api` job
  on each PR, say what breaks.
- An entry's lists aren't split by commit: a game whose pin is inside an
  entry's range reads the commits' tickets to tell which changes it has.

## Alternatives considered

- **ADR-0045's push for every game** — needs a token on each game's
  repository, which other people won't give.
- **An entry per commit** — needs a listing per commit, which only a
  build has; a skipped build would lose its commits' API changes.
- **The feed committed to the repository** — every push to `main` would
  need a second commit by a bot, and a token that may push to `main`.
- **Rebuilding the feed from history each build** — builds each past
  commit's listings with the nightly: too slow for every push, and the
  changelog already holds the history for people.
- **The changelog, grouped by version** — a game pinned by commit can't
  find its place in it.
