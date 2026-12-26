---
id: "4514"
title: "`shuyi changes` works for a game on a released engine: the change feed learns a release's tag after the fact, and refuses a build older than its newest entry"
type: bug
milestone: MVP
tier: 1
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
touches: ["crates/xtask/src/changes.rs", "crates/cli/src/contract/changes.rs", "docs/releasing.md"]
---

# 4514 — The change feed learns a release's tag, and refuses an older build

## Context

From the audit of 2026-12-22. All of it was read in the code; none of it
was run. Nothing fails today, because no engine is on crates.io yet.

`cargo shuyi changes` tells a game what changed since its pin. It reads
`changes.json` from the engine's site
([ADR-0169](../../docs/adr/0169-the-change-feed-a-pull-on-the-site.md),
[ADR-0171](../../docs/adr/0171-a-game-reads-the-change-feed-with-curl-from-its-pin.md)).

**1. A release's tag never reaches the feed.**

- A game on crates.io has a `registry+` source in its `Cargo.lock`, so its
  pin is a version, not a sha (`contract/changes.rs:872`). `locate` finds a
  version only by `commit.tag == "v<version>"` (`:446-448`). GitHub is
  asked about shas alone.
- The feed reads a tag from `git log`'s `%D` when it writes the entry that
  holds the commit (`crates/xtask/src/changes.rs:48`, `:220-224`). `run`
  then keeps every earlier entry as raw JSON (`:845-850`), and `build` at
  a commit that has its entry returns `None` (`:428-430`).
- A release is tagged after its commit is on `main`, `main`'s CI is green
  and the game has reported green (`docs/releasing.md`, *Before a
  release*). By then the Pages build of that push has normally run, and
  wrote `tag: null`.

So once 0.1.0 is out, `cargo shuyi changes` in a game pinned to it answers
`SH0001 the game's Cargo.lock pins v0.1.0: no commit of the feed`,
`--to 0.2.0` fails the same way, and the template's weekly
`engine-changes.yml` goes red. The tests miss it, because both fixtures
already hold the tag (`xtask` `changes/tests.rs:26`, the CLI's
`changes/fixture.json`).

**2. A re-run of an old Pages build puts a wrong entry first.** `build`
treats only an equal commit as "nothing new". Suppose the live feed is at B
and someone re-runs the Pages run of the older commit A (`--commit` is
`$GITHUB_SHA`, and a re-run keeps it):

- `git log B..A` succeeds with no line, so the new entry has no commit;
- its API diff runs backwards, so what came after A reads as removed;
- `listing.json` goes back to A, so the next build lists A..B again.

In the CLI, `answer` (`:894-899`) and `ends` (`:608-612`) take
`entries.first()` and need a commit in it, so every `shuyi changes` fails
with `the feed holds no commit` until the next good build. The site is the
feed's only store, so the wrong entry stays in it. It has never happened:
it takes one manual re-run of an old run.

**3. The file grows without end.** Every entry stays in `changes.json`, and
the CLI fetches it whole with `curl -fsSL --max-time 30`, uncompressed
(`:316`). 4084 measured the text answer for about one week at 736,050
bytes. The JSON's own size was not measured. A slow connection will reach
the 30 seconds first.

The first release waits for it: Nick put it on 2005's list on 2026-12-23
(`D-2026-12-23.1`).

## Nick input

None.

## Scope

**In:**
- **Tags filled in later.** `changes::run` reads every release tag with its
  commit, and gives a previous entry's commit its `tag` when that is null
  and the commit has one. Only the entries that change are written again.
  It runs when `build` gives no entry too. `SCHEMA` stays 1: the field is
  there already.
- **An older build is refused.** When `previous.commit` is no ancestor of
  `--commit`, the command fails and writes nothing: `the live feed is at
  <B>, which <A> doesn't descend from: run Pages on main's tip instead`.
- **The two files agree.** With both files there, the newest entry's `to`
  must be `listing.json`'s `commit`. If not, fail and say to run the build
  again. One file missing stays a supported restart (ADR-0169 §4).
- **The CLI passes over an entry with no commit** at the front, in `answer`
  and `ends`.
- **The download is compressed**: `--compressed` for the feed's request. A
  `curl` built without it refuses the flag, so such a refusal is tried once
  more without it. The 30 seconds become a stall limit (`--connect-timeout`,
  `--speed-limit` and `--speed-time`) for the feed, and stay for GitHub's
  compare.
- **A release starts a site build.** `docs/releasing.md` gets the step,
  beside its note on `gh workflow run pages.yml`, since a tag starts none.
- ADR-0169 §4 says "byte for byte": a short ADR amends it for this one
  fill-in and for the refusal. `docs/releasing.md:29-31` ("a release changes
  nothing in it") and `docs/change-feed.md`'s `tag` row follow.

**Out (do not do):**
- Splitting the feed into archives. The notes give the live file's size and
  its compressed size, and a new ticket follows if the compressed file is
  over 5 MB.
- Rewriting the old entries' marked lines (4084 does it).
- A `workflow_dispatch` from `release.yml`: it needs `actions: write`.

## Implementation steps

1. Write the failing tests first (below).
2. `crates/xtask/src/changes.rs`: a pure `parse_tags(text)` over `git
   for-each-ref --format=%(refname:short)%09%(objectname)%09%(*objectname)
   refs/tags` (the third field is an annotated tag's commit), kept to
   `is_release_tag`. Then `fill_tags(entries, tags) -> Vec<usize>`, the
   entries it changed, which `raw_entry` writes again.
3. In `build`, with a `previous`: `git merge-base <from> <to>` through the
   injected `git`, and compare its output with `from`. Don't use
   `--is-ancestor`: `changelog::system_git` turns every non-zero exit into
   an `Err`, so "no" and "failed" would look alike.
4. The check of the two files in `run`.
5. `crates/cli/src/contract/changes.rs`: one `newest(entries)`, the index of
   the first entry that holds a commit, for `answer`, `ends` and the default
   `to`. Then `curl_args` and its one retry.
6. The ADR and the docs. Then look at the live feed with `curl -sI` and
   `curl --compressed -w '%{size_download}'`, and write both sizes down.

## Acceptance criteria

- [x] A feed built at commit C with no tag, then built again after `v0.2.0`
      is put on C, holds `tag: "v0.2.0"` on C: once with a new commit, and
      once at the same commit.
- [x] **Guard:** a test takes that feed's text into the CLI's `read_feed`
      form (the two crates' tests share a fixture written by the first), and
      `changes` on a lock with `registry+` and `0.2.0` lists what came
      after.
- [x] An entry whose tags didn't change is byte for byte what it was.
- [x] A build at an ancestor of the feed's commit fails and writes no file.
- [ ] ~~A `changes.json` and a `listing.json` of two builds fail. Either file missing doesn't.~~ (not done: dropped, a failure there stops every publish of the site and no run again repairs the pair; the build warns and writes the listing again, ADR-0256)
- [x] A feed whose first entry has no commit still answers.
- [x] The compare request's arguments are unchanged, and no token goes with
      the feed's (`the_token_goes_with_a_compare_to_api_github_com_alone_on_curls_input`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`xtask`): `parse_tags` on a light tag, an annotated one and one
  that is no release; the fill-in; the refusal, with a fake git whose merge
  base is another commit; the mismatched pair.
- Unit (`shuyi-cli`): the empty first entry; the retry without
  `--compressed` through a fake runner; the release pin.

## Completion notes

The next build fills in a release's `tag` on an earlier entry; a build that
doesn't descend from the feed's last one fails and writes nothing, with or
without `listing.json`; a `listing.json` of another build is written again,
with a warning; the CLI passes over an entry with no commit; the feed
is fetched compressed, with a stall limit (ADR-0256).

- The live feed on 2026-12-23: 1,688,439 bytes, 197,314 compressed. Under
  5 MB, so no ticket to split it.
- The CLI's `released.json` is what the xtask's test writes, and that test
  holds it to the command's output.
- Deviations (from the review of PR 1133): two builds' files warn instead
  of failing; a lone `changes.json` no longer restarts the feed, so its
  entry follows the newest with no API diff. `docs/contract.md` named the
  old `curl` line and follows.
- Documentation: `docs/releasing.md`, `docs/change-feed.md`,
  `docs/contract.md`, ADR-0256. The skill pack's line on `shuyi changes`
  still holds.

Behaviour: shuyi-cli: `changes` asks `curl` for the feed compressed, and gives up after a 30-second stall instead of 30 seconds in all
Behaviour: shuyi-cli: `changes` answers over a feed whose newest entry holds no commit, where it failed with `the feed holds no commit`
Book: none, the chapter says what `changes` answers, not how it fetches or how the feed is built
Skills: none, no schema, template, format or problem code changed
Guard: `a_release_tagged_after_its_build_is_found_and_hears_what_came_after` reads the feed `a_tag_put_on_a_commit_after_its_build_is_filled_in_by_the_next` writes, and `a_build_the_feeds_commit_does_not_lead_to_writes_nothing`
Follow-ups: none
Coordinated: told 3390, 3857, 4261 and 4322 before the first edit; 4247 (4247 also edits docs/releasing.md: this ticket changes only its two bullets on the change feed and llms-full.txt, and whoever lands second merges)
