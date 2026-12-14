---
id: "3796"
title: "`shuyi changes` says the feed ends before the game's pin, naming the feed's newest commit, instead of listing old changes as new"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3796 — `shuyi changes` says the feed ends before the game's pin, naming the feed's newest commit, instead of listing old changes as new

## Context

`cargo shuyi changes` (3456, ADR-0171, `crates/cli/src/contract/changes.rs`)
reads the change feed (3455, ADR-0169) and lists each entry past the
game's pin. A new game's weekly workflow
(`templates/shuyi-default/base/.github/workflows/engine-changes.yml`,
3722) keeps an `engine-changes` issue holding the answer.

**What the game saw (2026-12-14).** The feed was stale: the site had
not published since 2026-12-05 (3955). Its newest commit is
`d67df23f5df39e4056d76260946cafc43f952853` (#837). The game pins
`670e4f93ee87a85ad379f5b9a7269bb49eba16b5` (committed 2026-12-12).
That commit is a descendant of `d67df23f`, 51 first-parent commits
later (`git merge-base --is-ancestor d67df23f 670e4f93` holds, and
`git rev-list --first-parent --count d67df23f..670e4f93` is 51).
`cargo shuyi changes --json` answered `ok: false`, `from: 670e4f93…`,
`to: d67df23f…`, with 40 entries for PRs #679–#840. The game already
has all of them. In the weekly workflow, that answer becomes an issue
telling the game to move its pin for changes it already has.
`--to c9b95f1a…` and `--to 5c0fe7a7…` (commits past the feed) answered
`SH0001` "`--to …: no commit of the feed`", which doesn't say where the
feed ends.

**Why.** `answer` in `changes.rs` (about line 505) locates `from` in the
feed's commits. When it isn't there, and the oldest entry has
`from: null` (the feed's first), the arm

```rust
(None, Rev::Sha(sha)) if oldest.from.is_none() => { /* "older than the feed" */ }
```

takes it as **older than the feed**, adds the limit "your engine … is
older than the feed, which starts at …", and `range` lists every entry
(`from.map_or(entries.len() - 1, …)`). The feed's first entry has
`from: null` for good, so every sha that isn't in the feed reads as
older: one newer than the feed's end, one older than its start, and one
off `main`'s first-parent line all get the same answer. ADR-0171 §4 and
its *Consequences*, `docs/change-feed.md` ("A sha in no entry is older
than the feed") and `docs/contract.md` (about line 1230) state this
rule. It was written while the feed was always current, so a pin past
its end couldn't happen.

**The class.** Any sha in no entry is guessed to be older. It covers
`from` from the lock, `from` given, and `to` (whose error names nothing
useful). The fix decides with evidence, and refuses when there is
none. No earlier ticket touched this (`tickets/done` searched for
`older than the feed` and `no commit of the feed`, and `git log -i
--grep='older than the feed'`).

## Nick input

`None.`

## Scope

**In:**
- **Ancestry, not a guess.** N is `entries[0].commits.last()`: the feed
  is newest first, and an entry's commits oldest first (`Feed`'s and
  `Place`'s docs in `changes.rs`). The compare is asked with a `--feed`
  file too. When a sha (from the lock, `--from` or
  `--to`) is in no entry, `changes` asks GitHub how it relates to the
  feed. It uses the feed's `repo` (`https://github.com/<owner>/<name>`)
  and GitHub's compare API,
  `https://api.github.com/repos/<owner>/<name>/compare/<base>...<sha>?per_page=1`,
  reading only its `status` (`ahead`, `behind`, `identical`,
  `diverged`). The request goes through the op's `Fetch`, which is
  `curl` (ADR-0171: no HTTP client crate). Call the feed's newest
  commit N (`entries[0]`'s last commit) and its first commit F (the
  oldest entry's first commit):
  - compare `N...sha` is `ahead`: the sha descends from N, but a
    branch's commit does too, so ask a second compare, `main...sha`
    (the repository's `main` by name):
    - `behind` or `identical` there: **on `main`, past the feed's end.**
      A failed answer with a new problem code (the next free `SH30xx`,
      `SH3022` today: "The engine's commit is past the change feed").
      Its error names N's short sha and date, and how far the sha is
      past it (`ahead_by` of the first compare: all commits, not
      first-parent only). Its help says nothing past N is known until
      the site publishes newer entries, so there is no list to give
      yet. It lists nothing and suggests no other command. The same
      holds for the pin from the lock, `--from` and `--to`.
      **Its limit, said in the error:** ancestry on `main` doesn't
      prove first-parent membership, and the feed lists `main`'s first
      parents only (`crates/xtask/src/changes.rs`, `log_args`). A
      branch's commit brought in by a merge commit is an ancestor of
      `main` that no feed will ever list. The compare API can't tell
      first parents, so the error says the commit is past the feed's
      end *if it is `main`'s own commit*. If it came in by a merge, the
      merge commit is the one to give once the feed holds it. Today
      `main`'s only merge commits (6, PRs #13–#32, `git log
      --first-parent --merges origin/main`) predate the feed, and PRs
      are squash-merged, so the case doesn't arise now. Once the feed
      passes such a commit, the `F...sha` rule below names it.
    - `ahead` or `diverged`: **off `main`** (a branch's commit):
      `SH0001`, saying the commit isn't on `main`.
    - No answer to the second compare: **unknown**, as below.
  - `behind`: compare `F...sha`. `behind` there means **older than the
    feed**. For `from` (the lock's pin or `--from`) that is today's
    answer: every entry, and the limit. For `--to` it is `SH0001`:
    "`--to <sha>` is older than the feed, which starts at F (its
    date)". Today an unlocated `--to` fails, and an older one still
    does; it never lists entries past the end that was asked for.
    Anything else from `F...sha` means a commit inside the feed's span
    that isn't on `main`'s first parents (a commit of a PR's branch):
    `SH0001`, saying to give the merge commit that brought it. Don't
    look the merge up.
  - `diverged`: **off `main`**: `SH0001`, saying so.
  - **No answer** (any `Fetch` error: no network, a rate limit's 403
    or 429, a 404 or 422 for a sha or prefix GitHub doesn't take, a
    body without `status`, a `repo` not on GitHub; and `identical`,
    which can't happen for a sha in no entry): **unknown**, a second
    new code (`SH3023` today: "The engine's commit can't be placed
    against the change feed"), never `SH3022`. The error names the
    argument that couldn't be placed (the lock's pin, `--from` or
    `--to`), and F and N with their dates. It says that commit is in
    neither, so it may be newer than the feed or older than its start.
    The help follows why the compare failed. After a 404 or 422 (GitHub
    has no such commit, or won't take the prefix), it says to check the
    sha or give all 40 digits. For the lock's pin, it says to check the
    engine's `source` line in `Cargo.lock`. A retry can't fix a typo.
    After no network, a 403 or 429, or a body without `status`, it says
    to rerun with network, with `GITHUB_TOKEN` set after a rate limit.
    For a `repo` not on GitHub, it says the feed's repository can't be
    asked. It never suggests putting a
    commit of the feed in that argument's place: a `--from` from the
    feed would ask for a different range, not the changes since the
    game's pin, and could list nothing while the feed holds changes the
    game lacks. Never list entries when the direction isn't known.
- **Authentication, optional.** `Curl` sends `Authorization: Bearer
  $GITHUB_TOKEN` to `https://api.github.com/` only, and only when the
  variable is set. Pass the header on stdin (`-H @-`), never in the
  arguments. The template's `engine-changes.yml` step sets
  `GITHUB_TOKEN: ${{ github.token }}`, since runners share an IP's
  unauthenticated limit (60 an hour). No other request carries it.
- **The feed's end, always said.** An answer with no `--to` adds a limit
  naming N's short sha and the date of its feed commit
  (`FeedCommit::date`): "the feed ends at d67df23f5df3, 2026-12-05", so a reader sees how current the feed is.
- **Docs, in the same PR.** Record the new rule as an ADR amending
  ADR-0171 §4 and its *Consequences* line on a commit off `main` (the
  `write-adr` skill). Update `docs/change-feed.md` ("A sha in no entry
  …"), `docs/contract.md` (`changes`, about line 1230), the new codes'
  pages `crates/cli/errors/SH3022.md` and `SH3023.md` (as `SH3021.md` is written), their
  `codes.rs` entries, and the template workflow's comment. The `--json`
  shape doesn't change.
- **The template's workflow on `SH3022`.** Today any error fails
  `engine-changes.yml`'s step and leaves the issue as it was. That
  would keep an issue written from the old answer, listing changes the
  game already has. When the `--json` answer's `code` is `SH3022` (the
  pin is known to be past the feed), the step writes `past_feed=true`
  to its output instead of exiting. `SH3023` (unknown: a rate limit,
  no network) is an error like any other: the step fails and the issue
  stays as it was, since it may hold changes the game hasn't got. The
  *Keep the engine-changes issue* step then closes an open
  `engine-changes` issue with a comment quoting the error (the feed
  ends at N, before the pin) and opens none. A last step fails the
  job, so the run is red until the site publishes. Every other error
  works as today.

**Out (do not do):**
- The stale feed itself, `pages.yml`: 3955.
- Call sites found by word in a migration (3728): a different part of
  `changes.rs` (`walk.rs` and the text's call-site lines). Either can
  land first.
- A copy of the engine's history in the feed, or `git` on the game's
  machine: the compare API answers in one request.
- The game's pin and the game's repository.

## Implementation steps

1. `crates/cli/src/contract/codes.rs` and `crates/cli/errors/`: add the
   two new codes, `SH3022` (past the feed) and `SH3023` (can't be
   placed). `cargo xtask` lists it where the other codes are listed
   (the problem codes' pages, the skill pack's list if one names
   codes).
2. `crates/cli/src/contract/changes.rs`: add a function
   `relation(feed: &Feed, base: &str, sha: &str, fetch: &dyn Fetch) ->
   Result<Relation, String>`, where `Relation` is `Ahead { by: u64 }`,
   `Behind`, `Diverged` or `Identical`, parsed from the compare
   answer's `status` and `ahead_by` with `serde_json`. Error when
   `repo` isn't a `https://github.com/<owner>/<name>` URL.
3. `answer`: take `fetch`, which `changes_with` already has. Replace
   the `(None, Rev::Sha(sha)) if oldest.from.is_none()` arm, and the
   `to` arm's `Ok(None)`, with the table in the Scope. A `Rev::Version`
   (a release tag) in no entry stays `SH0001` as today.
4. `Curl::fetch`: build its arguments and its stdin in a pure function
   (`curl_args(url, token) -> (Vec<String>, Option<String>)`) that the
   test reads. Add the token header for `api.github.com` as the Scope
   says.
5. The limit naming the feed's end.
6. Docs and the ADR (Scope), and
   `templates/shuyi-default/base/.github/workflows/engine-changes.yml`:
   its `env` and the `SH3022` path (Scope).
7. `.github/workflows/ci.yml`, the step *engine-changes publishes a
   report and stops on an error* (about line 1025): add a third case
   whose stand-in `cargo` answers `--json` with `{"ok":false,"error":
   "…","code":"SH3022"}`. Check that the step's output has
   `past_feed=true`, that it writes no body, and that the step exits 0.
   The close itself is a `gh` call; check it by reading the workflow
   the same way (`yq`): the keep step closes when `past_feed` is true,
   and a failing step follows it.

## Acceptance criteria

- [ ] With the fixture feed, a pin whose compare against the newest commit answers `ahead` (`ahead_by: 51`), and whose `main...sha` compare answers `behind`, fails with `SH3022`. The error names the feed's newest commit and its date and says the pin is 51 commits past it, and no entries are listed.
- [ ] `--to` a sha past the feed answers the same code, naming the feed's newest commit.
- [ ] A sha `ahead` of the newest commit whose `main...sha` compare answers `ahead` or `diverged` (a branch's commit) answers `SH0001`, saying it isn't on `main`.
- [ ] `--to` a sha older than the feed (`behind` the first commit) answers `SH0001`, naming the feed's first commit and its date, and lists nothing.
- [ ] A failed compare, a rate limit's 403 included, answers `SH3023`, never `SH3022`. The template's workflow then fails its step and leaves the `engine-changes` issue as it was (a fourth case in CI's `templates` job).
- [ ] The template's workflow, on an `SH3022` answer, closes the open `engine-changes` issue with a comment naming the feed's end, opens none, and fails its run. CI's `templates` job checks the step's `past_feed=true`.
- [ ] A pin `behind` the newest and `behind` the first commit is listed as today, with the "older than the feed" limit.
- [ ] A pin `behind` the newest and `ahead` of the first commit answers `SH0001`, saying it isn't on `main`'s first-parent line.
- [ ] A `diverged` pin answers `SH0001`, saying it is off `main`.
- [ ] A failed compare (an error from `Fetch`) fails with `SH3023`, naming the feed's first and newest commits with their dates, and lists nothing.
- [ ] `GITHUB_TOKEN` reaches only `api.github.com` requests, through stdin. A test reads the arguments `Curl` builds and finds no token in them.
- [ ] An answer without `--to` carries the limit naming the feed's newest commit and its date.
- [ ] The ADR, `docs/change-feed.md`, `docs/contract.md`, the code's page and the template's workflow say the new rule.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/cli/src/contract/changes/tests.rs`): a fake `Fetch` that
  answers the feed at `FEED_URL` and a canned compare JSON per URL
  (`{"status": "ahead", "ahead_by": 51}` and the others). One case per
  acceptance line. The existing "older than the feed" case
  (`run(&dir, Some("0123456789abcdef"))`) gets `behind` answers.
- Unit: `relation` on a `repo` not on GitHub, and on a compare body
  without `status`.
- Unit: the arguments `Curl` passes for an `api.github.com` URL with
  `GITHUB_TOKEN` set, and for the feed's URL.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
