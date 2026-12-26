---
id: "4581"
title: "A new worktree of a game takes its private files from the main checkout instead of downloading them again"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4527"]
nick_input: none
completed:
touches: ["crates/cli/src/private_assets.rs", "skills/shuyi-worktrees/**", "skills/shuyi-private-files/**"]
---

# 4581 — A new worktree takes the private files from the main checkout

## Context

A coding agent works in a git worktree of its own (the `shuyi-worktrees`
skill). A game's private files sit in `private/`, a checkout that the game
ignores in git, so each new worktree starts without them:

- `private_assets::fetch` (`crates/cli/src/private_assets.rs`:135) always
  clones from the repository's address when there is no checkout (:160).
  Every worktree downloads the pinned art and sound again and keeps its own
  copy of the objects, though the main checkout beside it has them.
- Nothing tells the agent. The `shuyi-worktrees` skill doesn't mention the
  private files, and a build without them silently uses the public
  placeholders (ADR-0111). So an agent in a new worktree can test the wrong
  game.

`cargo shuyi seed-target` already does this for a worktree's compiled
crates: it hard-links them from the main checkout, so they take no disk of
their own.

**What it is worth is not measured.** It is one download of the pinned
files and one set of objects per worktree. For an invented case, 200 MB of
files and 10 worktrees, that is 2 GB fetched and kept, against 200 MB.
Step 1 replaces that with a real number.

`4527` is needed first: today `fetch` goes to the network even when the
commit is already here, so a copied checkout would gain little.

## Nick input

None.

## Scope

**In:**
- With no checkout, `private-assets` looks for the game's main worktree. If
  that has a checkout of the same repository, the new one is made from it by
  a local clone, whose objects git hard-links. Else, and after any failure,
  it clones from the address as today.
- The new checkout is independent: removing the main one breaks nothing,
  and both may be on a branch of the same name.
- The summary says where the files came from.
- `shuyi-worktrees` gets a step: in a game with private files, run
  `cargo shuyi private-assets` in the new worktree before its first build.

**Out (do not do):**
- `git worktree add` from the main private checkout. The two would share
  branches and one store: a branch can be checked out in one of them only,
  and deleting the main checkout breaks the others.
- Taking files from a worktree that isn't the main one.
- Running it from a hook or from `seed-target`: the skill says it.
- CI: a runner has one checkout.

## Implementation steps

1. **Prove it first, by hand, in a scratch folder.** Make a `blob:none`
   sparse clone at a pin from a local bare repository, as `fetch` does. Then:
   - `git clone --local --no-checkout --config core.longpaths=true
     <main>/private private`;
   - `git remote set-url origin <url>`, and set
     `remote.origin.promisor=true` and
     `remote.origin.partialclonefilter=blob:none`, so git knows that an
     object it lacks can be fetched;
   - the sparse folders and the checkout of the pin, with the bare
     repository moved away.

   Try it on Windows and on Linux. On a real game with private files, write
   down the seconds and bytes of a plain clone and of this. **Stop** if git
   needs the network for it, or if the saving is under 5 seconds and 20 MB:
   then do only the skill's step, and close the ticket with the numbers.
2. Find the main worktree: the first line of `git worktree list
   --porcelain`, run in the game's root, as the `shuyi-worktrees` skill
   finds it. Not the main one, the same folder, or no git: clone as today.
3. Take it only when `<main>/<checkout>/.git` is there and its `origin`
   address equals `url`.
4. A local clone names the source's own branches `origin/…`, unpushed ones
   too. Give the new checkout the source's `refs/remotes/origin/*` instead,
   so `origin/main` means the repository's `main`. `--pin` trusts it, after
   a fetch of its own.
5. On any failure, remove what the attempt made and clone from the address.
   The removal is a line in `contract/paths.rs`'s `REMOVES_FOLDERS`, with
   why it is safe: `has_entries` has refused a folder that held anything.
   Git's object files are read-only: test the removal on Windows.
6. Then the rest of `fetch` runs as for a checkout that was there.
7. The two skills, and the module's docs.

## Acceptance criteria

- [ ] The numbers of step 1 are in the completion notes, with the machine
      and git's version.
- [ ] With the remote deleted and the main checkout at the pin, a second
      worktree's `private-assets` succeeds, and holds the same files in the
      same sparse folders.
- [ ] With the main checkout at another pin, the new worktree gets its own
      pin, and the main checkout's `HEAD`, branch and files don't change.
- [ ] After the main worktree's `private/` is deleted, the new one still
      checks out both commits, and `git fsck` finds no fault.
- [ ] An unpushed branch of the main checkout is no `origin/…` branch in
      the new one.
- [ ] Another `origin` address, no main checkout, or a local clone that
      fails: the files come from the address, as today.
- [ ] `--library` in the new worktree works.
- [ ] The existing tests pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration, on `private_assets.rs`'s `Scratch`: `public/` becomes a git
  repository with a second worktree, and the cases above run with
  `remote.git` there and gone. They need git and no network.

## Completion notes

*(Filled in by the session that completes the ticket.)*
