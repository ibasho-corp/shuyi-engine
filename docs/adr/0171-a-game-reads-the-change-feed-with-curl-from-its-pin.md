# ADR-0171: A game reads the change feed itself: `changes`, the first op on the network, through `curl`, from the game's pin

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 3456; 3722 (a new game's weekly workflow); 3455 (the feed), 2523 (the `shuyi-upgrade`
  skill runs `changes` first)
- **Extends:** [ADR-0169](0169-the-change-feed-a-pull-on-the-site.md)
  (who reads the feed: every game, by itself) and
  [ADR-0022](0022-the-tool-contract-answers-with-limits-schemas-by-version-and-a-session-over-the-harness.md)
  (an op that reads the network)
- **Governs:** `crates/cli/src/contract/changes.rs`,
  `crates/cli/src/contract/changes/`, `docs/change-feed.md`,
  `templates/shuyi-default/base/.github/workflows/engine-changes.yml`

## Context

ADR-0169 publishes what a game sees change in the engine at
`changes/changes.json` on the engine's site, one entry per build of
`main`, each a range of first-parent commits, read with no token. Nick
(2026-11-28): other people's games must hear about engine changes
without giving us a token, and their agents should "read changes, query
the codebase, make changes".

What there was:

- No op read the network. `docs` searches what the binary embeds
  (ADR-0154); the ops that need no game program run in
  `contract::cli::without_project`, and `shuyi mcp` makes each op a tool.
- A game's pin is in its `Cargo.lock`: each engine crate's `source` is
  `git+…#<sha>` (every `shuyi new` game today), `registry+…` or
  `sparse+…` (a release, once there is one), or absent (a path checkout).
- `shuyi-cli` has no HTTP client; `xtask` already shells out to `curl`,
  which Windows 10 and later, macOS and GitHub's runners have.
- ADR-0045's push reaches only the repositories we hold a token for.

## Decision

1. **`shuyi changes [--from <rev>] [--to <rev>] [--feed <file | URL>]`**
   (`crates/cli/src/contract/changes.rs`, `Op::Changes`) is a contract op
   that needs no game program: it runs in `without_project`, and in MCP
   as a one-off tool answered by `mcp::host::one_off`. Its answer lists
   each entry past the pin, oldest first, with each migration's call sites
   in the game's `*.rs` and `Cargo.toml` files (by file, line and column
   in characters; `target/`, dot-folders and a nested `[workspace]` left
   out). It is ok when nothing listed holds a line, an API line or a call
   site: the engine is current. Quiet entries are counted, not listed.
2. **The network, only the engine's site, through `curl`.** The feed is
   fetched with `curl -fsSL --max-time 30` (`FEED_URL`, or a URL given to
   `--feed`), behind the `Fetch` trait the tests replace. No HTTP client
   crate joins `shuyi-cli`, and nothing of it reaches a game's run-time
   crates. `--feed <file>` makes the op offline. A fetch that fails is
   `SH3004`, naming the URL.
3. **The feed is read as a mirror of 3455's types.** `xtask` is no
   dependency of `shuyi-cli`, so the op deserializes its own copy of the
   entry; unknown fields are skipped, and a test reads 3455's snapshot
   feed into it and writes it again equal, so the two can't drift. A
   feed whose `schema` isn't 1 is an error that says to update the
   engine's tools.
4. **A pin is found by its sha; a release by its tag.** The lock's pin is
   a sha (`git+`), a version (`registry+`, `sparse+`; the commit tagged
   `vX.Y.Z`) or nothing (a path, or engine crates at two pins: the error
   names `--from`). A sha or a prefix of 7 hex digits at least is matched
   against every entry's `commits`; a prefix two commits share is an
   error. The entry holding the pin is listed when the pin isn't its last
   commit, marked `partial`, since the feed doesn't say which commit made
   which change. A sha in no entry, with the feed's first entry starting
   at `from: null`, is taken as older than the feed: every entry is
   listed, with a limit that the changelog says what came before.
5. **API lines carry no call sites.** The compiler finds those once the
   pin moves; a search for a removed item's name would guess. The answer
   says so once, as a limit.
6. **A new game watches its own pin** (ticket 3722).
   `templates/shuyi-default/base/.github/workflows/engine-changes.yml`
   runs `cargo shuyi changes` each Monday (06:17 UTC) and on demand, and
   with the game's own `GITHUB_TOKEN` (`issues: write`) keeps one open
   issue labelled `engine-changes` holding the text answer, or closes it
   once the pin is current. This is how the engine reaches every game with
   none of ours: the game pulls, with its own token. Deleting the file
   turns it off.

## Consequences

- Any game, and its agent, gets the plan for moving its pin with one
  command or one MCP call; 2523's skill starts from it.
- `cargo shuyi changes` builds the game's tool program first, as every
  `cargo shuyi` command does: a game that doesn't build runs it with a
  `shuyi` of its own (`shuyi changes` in the game's folder).
- A game older than this op's engine has no `changes` until its pin
  passes it; its workflow is added by `shuyi new` only.
- A commit off `main`'s first-parent line reads as older than the feed;
  the limit says so.
- A machine with no `curl` answers `SH3004` with `curl`'s own error;
  `--feed` works there.

## Alternatives considered

- **An HTTP client crate (`ureq`, `reqwest`)** — weighs on every game's
  tools and adds TLS to the dependency tree, for one GET a week.
- **`xtask`'s types as a dependency** — `xtask` is the engine's own tool
  and isn't published; a test holding the copy equal is enough.
- **A pull request opened by the workflow that moves the pin** — moving
  the pin needs the code changes the answer lists, which an agent or a
  person makes (2523).
- **Call sites guessed for API lines** — a removed item's name searched
  in the game's code would find names that only look the same; left until real entries show
  which searches are worth it.
- **ADR-0045's push for every game** — needs a token on each game's
  repository.
