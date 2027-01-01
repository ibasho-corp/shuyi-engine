---
id: "4527"
title: "shuyi private-assets works offline when the pin is already here, and --pin checks the credits of the commit's files, not of what lies in the folder"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/private_assets.rs"]
---

# 4527 — `shuyi private-assets` asks its own commit first

## Context

`shuyi private-assets` puts a game's private checkout at the commit
`private.rev` names, and `--pin` writes that commit. Both ask the wrong
place (`crates/cli/src/private_assets.rs`, read on 2026-12-22, not run):

1. **A checkout already at the pin still needs the network.** `fetch`
   (:135) runs `git fetch --quiet origin` (:153) before it compares `HEAD`
   with the pin (:187). So a run that has nothing to do costs a round trip,
   and fails offline or on a machine without the key. The last case of
   `a_fetch_says_why_it_failed` (:819) asserts that failure.
2. **`--pin` reads the credits off the disk, not off the commit.** For a
   game that sets `private_assets.credits`, `uncredited` (:255) walks the
   credited folders with `files_below` (:240). That differs from the commit
   it is about to pin in two ways:
   - **Ignored files are counted.** The `.gitignore` that `shuyi repos`
     writes ignores `.DS_Store`, `Thumbs.db` and `desktop.ini`, so `git
     status` is clean, and `--pin` then refuses because `.DS_Store` "has no
     credit".
   - **Files not checked out are missed.** A credited folder outside the
     sparse checkout isn't a directory, so it counts as credited (:271) and
     the pin is written. It takes a `credits.folders` entry that isn't in
     `folders`, or the library when it wasn't fetched.

   `shuyi new` doesn't set `credits`, so this half reaches only games that
   turned the check on.

**Last fixed:** no earlier ticket fixed either. 3401 (done) changed only
what `--pin` says.

## Nick input

None.

## Scope

**In:**
- `fetch` asks the network only when it needs a commit that isn't in the
  checkout's store.
- `uncredited` lists the files of `HEAD` with git. `files_below` goes.

**What still needs the network:** the checkout is a `blob:none` clone, so
files it never held are downloaded when they are first checked out. That is
`--library` the first time, a folder newly added to `folders`, and a pin
whose commit is here but whose files aren't.

**From 3445 (done):** with `private_assets.pin_dir`, `fetch` builds with
the effective pin (`private_assets/pins.rs`, `resolve`). It needs the base's
commit and each pin file's in the store: fetch only when one isn't.
`resolve` leaves a checkout already at that pin as it is, and asks the
network only for a commit it lacks. `pin` and `--add` share `ready_to_pin`,
where `uncredited` is called.

**Out (do not do):**
- One download shared by a game's worktrees (4581 does it).
- `--pin`'s own `git fetch` (:317): it must know today's `origin/main`.
- Which files `NOTICES.txt` lists (2223 does it). It asks which bought
  files are in the build, and the build reads the disk, so it can't use
  this list of the commit's files.
- A credit for a `.gitkeep`: `credits::uncredited` still lets off only a
  `README.md` at the folder's root.

## Implementation steps

1. A function `has_commit(checkout, pin)` that runs `git cat-file -e
   <pin>^{commit}` with `GIT_NO_LAZY_FETCH=1`. Without the variable, git
   goes to the network by itself for an object a partial clone lacks. Say
   in its docs which git first knows the variable: an older one only costs
   the round trip of today.
2. In `fetch`, for a checkout that is there: run `git fetch` only when
   `!has_commit(..)`. The rest stays: the sparse folders, the check of an
   empty index, and the checkout of the pin when `HEAD` isn't there.
3. A checkout of the pin that fails for lack of the network keeps today's
   message ("can't check out the pinned commit …") with git's own words
   under it.
4. `uncredited`: `git ls-tree -r -z --name-only HEAD -- <dir>/`, split on
   NUL, with `<dir>/` taken off each path. A `blob:none` clone has every
   tree, so it works whatever is checked out. `pin` has checked before that
   nothing is uncommitted, so `HEAD` is what will be pinned.
5. The end of `a_fetch_says_why_it_failed` moves to a pin that isn't in
   the store. A new test covers the pin that is.

## Acceptance criteria

- [ ] With the checkout at the pin and `remote.git` deleted, a plain fetch
      succeeds, gives the same summary, and still copies out
      `private_assets.copies`.
- [ ] With the pin's commit and files in the store and the checkout
      elsewhere, the same: a full clone moves from `two` to `one` with no
      remote.
- [ ] A pin that isn't in the store, with no remote, fails with "can't read
      …" as today, and `a_fetch_sees_commits_pushed_after_the_clone` passes
      unchanged.
- [ ] `--pin` succeeds with an ignored `.DS_Store` in a credited folder.
- [ ] `--pin` refuses an uncredited file in a credited folder that isn't
      checked out, naming it.
- [ ] Guard: the tests above; no code of the module lists the credited
      files from the disk (`files_below` is gone).
- [ ] The completion notes have a `Behaviour:` line (`shuyi-cli`: no
      network at the pin; a game whose credited folder was never checked
      out may be refused at its next `--pin`) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534): `shuyi-private-files` §2 says when the network is needed.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration, on the module's scratch repositories (`Scratch`): the cases
  above. They need git and no network.
- A file name with a space and one with a letter outside ASCII in a
  credited folder: `-z` keeps them as they are.

## Completion notes

*(Filled in by the session that completes the ticket.)*
