# ADR-0219: A sha in no entry of the change feed is placed by GitHub's ancestry, never guessed older

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related tickets:** 3796; 3955 (the stale feed that showed it)
- **Amends:** ADR-0171 §2 (the op asks GitHub's API too, with `GITHUB_TOKEN` when set); ADR-0171 §4 (a sha in no entry is placed by ancestry, and refused when GitHub doesn't say); ADR-0171 §6 (the workflow closes its issue and fails on `SH3022`)
- **Governs:** `crates/cli/src/contract/changes.rs`,
  `crates/cli/src/contract/changes/`, `crates/cli/errors/SH3022.md`,
  `crates/cli/errors/SH3023.md`, `docs/change-feed.md`,
  `templates/shuyi-default/base/.github/workflows/engine-changes.yml`

## Context

ADR-0171 §4 took a sha in no entry of the feed, with the feed's first
entry at `from: null`, as older than the feed, and listed every entry.
That held while the feed was always current. On 2026-12-14 it wasn't:
the site hadn't published since 2026-12-05 (3955), the game's pin was 51
first-parent commits past the feed's newest, and `changes` listed 40
entries the game already had. The game's weekly workflow turned that
into an issue telling it to move its pin for changes it had. A `--to`
past the feed answered `no commit of the feed`, which said nothing of
where the feed ends.

The feed's first entry has `from: null` for good, so the rule read
every sha it didn't hold as older: one newer than the feed's end, one
older than its start and one off `main` alike. Only the engine's history
tells them apart, and a game's machine has none of it: the game pins by
`Cargo.lock`, with no clone of the engine.

GitHub's compare API (`GET /repos/<owner>/<name>/compare/<base>...<head>`)
answers in one request how `head` relates to `base`: `status` is
`ahead` (it descends from `base`, `ahead_by` commits on), `behind` (an
ancestor), `diverged` or `identical`. It reads public repositories with
no token, 60 requests an hour per address; GitHub's runners share their
addresses, so a workflow should send its own token.

## Decision

1. **Ancestry, asked of GitHub.** When the lock's pin, `--from` or `--to`
   is a sha in no entry, `changes` asks the compare API of the feed's
   `repo` (`https://github.com/<owner>/<name>`), reading only `status`
   and `ahead_by` (`relation` in `changes.rs`). With N the feed's newest
   commit (`entries[0]`'s last) and F its first (the oldest entry's
   first):
   - `N...sha` `ahead`, then `main...sha` `behind` or `identical`: on
     `main`, past the feed's end: **`SH3022`**, naming N, its date and
     `ahead_by` (all commits, not first parents only). Nothing is listed:
     nothing past N is known until the site publishes.
   - `N...sha` `ahead`, then `main...sha` `ahead` or `diverged`, or
     `N...sha` `diverged`: off `main`: `SH0001`.
   - `N...sha` `behind`, then `F...sha` `behind`: older than the feed.
     For `from`, every entry, with the limit of ADR-0171 §4 (when the
     oldest entry has `from: null`; else `SH0001`). For `--to`,
     `SH0001` naming F and its date: a range never ends past what was
     asked.
   - `N...sha` `behind`, then anything else from `F...sha`: inside the
     feed's span, not on `main`'s first parents (a branch's commit):
     `SH0001`, saying to give the merge commit.
   - No answer (any fetch error, a body without `status`, a `repo` not on
     GitHub, or `identical` against N, which can't be for a sha in no
     entry): **`SH3023`**, naming the argument, F and N with their dates.
     Its help follows why: a 404 says to check the sha (the lock's
     `source` line for the pin) and that running it again won't help; a
     422 (a prefix GitHub won't take, or GitHub limiting requests) says
     to check it and, if it is right, to run it again later; no network,
     a 403 or a 429 says to run it again with `GITHUB_TOKEN` set; a
     `repo` elsewhere says it can't be asked. It never suggests a commit of the feed in the
     argument's place, and nothing is listed.
   A release (`X.Y.Z`) in no entry stays `SH0001`: a tag names no place.
2. **The limit of ancestry, said.** The compare API can't tell `main`'s
   first parents from the commits merges brought in, and the feed lists
   only first parents. `SH3022`'s error says the commit is past the feed
   *if it is `main`'s own commit*, and that a commit a merge brought in
   is given as its merge commit once the feed holds it. `main`'s merge
   commits all predate the feed and PRs are squash-merged, so it doesn't
   arise today; once the feed passes such a commit, the `F...sha` rule
   names it.
3. **The token, to GitHub's compare API alone, on stdin.** A compare
   goes through `Fetch::compare`, a feed through `Fetch::fetch`: the
   request's purpose decides, never its URL's shape. `Curl` sends
   `Authorization: Bearer $GITHUB_TOKEN` only with a compare, only to
   `https://api.github.com/`, and only when the variable is set, as a
   header read from its standard input (`-H @-`), never in its
   arguments (`curl_args`, which a test reads). The feed's own request
   carries none, even a feed given at `api.github.com`. A commit the
   feed names goes into a compare's URL only as a sha (7 to 40 hex
   digits; `main` is only ever the op's own base): any other is
   `SH3023`, saying the feed is broken. The `repo`'s owner and name are
   letters, digits, `-`, `_` and `.`, never a part of dots alone (`.`,
   `..`), so the URL stays `repos/<owner>/<name>/compare/…`.
4. **The feed's end, always said.** An answer with no `--to` carries the
   limit `the feed ends at <N's 12 digits>, <its day>`.
5. **The workflow on `SH3022`.** The template's `engine-changes.yml`
   gives its changes step `GITHUB_TOKEN`. On an `SH3022` answer the step
   writes `past_feed=true` and no body, the keep step closes an open
   `engine-changes` issue with a comment quoting the error and opens
   none (only in a run on the default branch, whose pin the issue was
   written for), and a last step fails the run, red until the site
   publishes.
   `SH3023`, and any other error, fails the step and leaves the issue as
   it was: it may hold changes the game hasn't got.

## Consequences

- A stale feed no longer tells a game to move its pin for changes it
  has; the game's workflow says the feed ends before its pin, and its run
  stays red until the site publishes.
- `changes` reads the network twice more when the pin is in no entry;
  the feed given as a file (`--feed`) still asks GitHub then. Offline, a
  pin in the feed works as before, and one outside it is `SH3023`.
- A commit off `main`'s first-parent line no longer reads as older than
  the feed: it is `SH0001`, saying which kind.
- A feed on a forge other than GitHub can't place a sha outside it.
- `--json`'s shape doesn't change; two codes are added, and an
  unlocated `--to` sha answers by the table above instead of `no commit
  of the feed`.

## Alternatives considered

- **A copy of the engine's history in the feed** (every first-parent
  sha since the start, or a bloom of them) — grows the feed without end,
  and still can't place a commit newer than the feed.
- **`git` on the game's machine** (`git fetch` of the engine, then
  `merge-base`) — needs a clone of the engine's history and `git` on
  every machine `changes` runs on; one compare request answers the same.
- **Keep the guess, and say it in a limit** — the workflow can't read a
  limit, so the issue would still list changes the game has.
- **An HTTP client crate for the API** — ADR-0171's reasons hold: `curl`
  does one GET as well.
