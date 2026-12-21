---
id: "4054"
title: "shuyi repos seeds a private repository that exists with no commit, instead of calling it there and failing at the pin"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4054 — shuyi repos seeds a private repository that exists with no commit

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), found while making its
   repositories on 2026-12-19 at engine revision `aec2415` (the `shuyi`
   CLI 0.1.0 built from it). The request is this engine ticket.
2. **The job:** a person who made the private repository by hand first
   (`gh repo create <owner>/<name> --private`, empty) runs `shuyi repos`
   and gets the same private repository, seeded, as if `repos` had made
   it.
3. *(No friction review: a bug met while setting up a new game.)*
4. **What happened:** in a game made by `shuyi new … --set
   private-files=yes --private-url https://github.com/<owner>/<name>.git`,
   after the private repository was created empty, `shuyi repos --owner
   <owner>` planned the private repository as `there` ("its README and
   files/ …, docs/, library/"), then failed at the pin step:
   `error[SH3014]: finding the private repository's main failed … gh:
   Git Repository is empty. (HTTP 409)`.
   - `observe_private` (`crates/cli/src/repos.rs`, about line 1071)
     answers `Some(PrivateRepo)` from the repository's existence alone
     (`repo_there`), so `Step::new(Thing::PrivateRepo, private.is_none())`
     (line 587) marks the repository and its first commit as there.
   - `make_pin` (about line 1606) then reads `repos/<repo>/commits/main`,
     which GitHub answers 409 for a repository with no commit.
   - The game's own repository already tells the two apart:
     `observe_game` reads its branch (`pushed`), and `gh_get` maps 409 to
     `Got::Missing` for a branch (line 743). The private side never asks.
   - Workaround used: the first commit made by hand from
     `crates/cli/src/repos/private-readme.txt`, `gitattributes.txt`,
     `gitignore.txt` and `private_files()`'s folder list, pushed, then
     `repos` run again: every later step was made.
5. **The class:** every repository `repos` observes must say "there
   with its first commit" only when the commit is there. Today that is
   the game's and the private one; a third one later is held by the same
   guard.

**Last fixed:** no earlier ticket fixed this. 2591 (done) wrote `repos`;
its tests (`crates/cli/src/repos/tests.rs`, over `fake.rs`) cover a
private repository that is missing or seeded, not one that is empty.

## Nick input

None.

## Open questions

- Q1 [technical] How is the first commit pushed to an existing empty repository? | default: commit in a temporary folder and push through the host | settled by agent: Scope, *Settled by the cold read*
- Q2 [fact] Can the fake answer 409? | default: it gains that answer | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) How does the guard list the steps? | default: `Thing::makes_first_commit()`, exhaustive | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `observe_private` reads the private repository's `main` (as
  `observe_game` reads the game's branch) and records whether it has a
  commit.
- The plan splits the private repository into two lines when it exists
  empty: the repository `there`, and its first commit `to make`.
- `make_private_repo` gets a path that pushes the first commit to an
  existing empty repository (no `gh repo create`), with the same files
  and the same commit message.
- A repository that exists with commits but without the first commit's
  files is left alone, as today (it is the person's).
- **Guard:** a test in `crates/cli/src/repos/tests.rs`, over the fake
  host, of an empty private repository (409 on its `main`): the plan
  seeds it and the pin step reads the new commit. And a test that every
  `Thing` whose step makes a first commit is observed by its branch, not
  its existence only, so a new repository kind can't repeat this.

- **Settled by the cold read:**
  - The new path builds the same files in a temporary folder, commits them and pushes to the repository's URL through the host, in place of `gh repo create`.
  - The fake host gains an answer of 409 for `commits/main` of an empty repository.
  - The guard iterates `Thing`'s variants through a `Thing::makes_first_commit()` with an exhaustive match, so a new variant must answer it.

**Out (do not do):**
- Seeding a repository that has commits.
- Any change to the game repository's steps (they already work).

## Implementation steps

1. Read `observe`, `observe_private`, `observe_game`, `plan`'s steps for
   `Thing::PrivateRepo`, `make_private_repo` and `make_pin`, and the
   fake host (`crates/cli/src/repos/fake.rs`).
2. Add the `main` read to `observe_private`, and a seeded flag to
   `PrivateRepo`.
3. Split the plan's line and add the push-to-existing path.
4. Write the guard tests, and a line in the `shuyi-private-files`
   skill's setup section.

## Acceptance criteria

- [x] Over the fake host, a private repository that exists with no commit is planned as `there` with its first commit `to make`, and `repos` seeds it and pins its commit.
- [x] A missing private repository and a seeded one are planned and made as before (the existing tests pass unchanged).
- [x] The guard test fails if a step that makes a first commit is observed by existence alone.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the plan for missing, empty and seeded private repositories.
- Integration: `repos` end to end over the fake host for the empty case.

## Completion notes

`observe_private` reads the private repository's `main` (`branches/main`, as `observe_game` does) into `PrivateRepo::seeded`. The plan keeps `private-repository` as `there` for an empty repository and adds a `private-first-commit` step, `to make`, right after it. That step builds the same files as `make_private_repo` (one shared function, `private_first_commit`) in a temporary folder and pushes them to the repository's URL with `git push`, with no `gh repo create`. A missing repository is made as before, in one step; a repository with commits is left alone. The report's line for a `there` private repository now says `as it is`, not the README's file list it didn't write.

Guard: `a_repository_that_makes_a_first_commit_is_observed_by_its_commit_not_its_existence` iterates `Thing::ALL`; `Thing::makes_first_commit` is an exhaustive match, so a new kind must answer it, and the test fails for one whose repository there with no commit plans no first commit (its arm must say how that repository is empty). The fake host answers 409 for an empty repository's branches and commits.

Tests: the plan for an empty private repository, and `repos` end to end for it (seeds, pins its commit, runs again with nothing to make). The existing tests pass; only `everything()` gained the `seeded: true` field.

Behaviour: shuyi-cli: `repos` seeds a private repository that exists with no commit (a new `private-first-commit` step in its report) instead of failing at the pin with `SH3014`; a `there` private repository's line reads `as it is`.
Book: none, `repos` is described in the book only as making the private repository, which still holds.
Skills: none beyond the line added to `shuyi-private-files`' setup section; no schema, template, format or problem code changed.
Game: nothing to adopt, a fix in the `shuyi` CLI the game gets at its next pin bump; Wurmvor Idle's workaround of a hand-made first commit is no longer needed.
Coordinated: no peers reachable (the two peers `announce` listed, 3612 and 4050, were not found by `send_message`).
Follow-ups: none
