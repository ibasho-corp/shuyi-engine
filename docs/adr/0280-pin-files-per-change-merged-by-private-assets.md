# ADR-0280: Each change to the private files has its own pin file, merged by `private-assets`

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3445, game#1402
- **Amends:** ADR-0111 §2 (`private.rev` is the base pin, beside a folder of
  pin files); ADR-0111 §5 (the action merges them, and a workflow folds
  them)
- **Governs:** `crates/cli/src/private_assets.rs`,
  `crates/cli/src/private_assets/`,
  `templates/shuyi-default/private-files/`

## Context

One line of `private.rev` pinned a game's private files (ADR-0111). Two
changes open at once both edited it, so each merge left the others in
conflict, and each waited for the private `main` to hold nothing but what
the game's `main` was ready for. Visions of Shuyi solved it for itself
(game ADR-0135) with a command, a shell script and a workflow of its own.
Nothing in them is about that game.

## Decision

1. **`private_assets.pin_dir`** names a folder of pin files. Without it,
   the default, nothing changes. A new game with private files has
   `private.d`.
2. **The base** (`pin_file`) names a commit on the private `main`, and only
   moves forward. **A change in flight** adds `<pin_dir>/<branch>.rev`,
   naming the head of its private branch, which has no `/` in its name.
   `--add` writes it once everything is committed, each file of a credited
   folder has its credit (as for `--pin`), and the head is pushed. It need
   not be on the private `main`, as `--pin`'s must.
3. **The effective pin** is the base merged with each pin file in file-name
   (byte) order. A pin the result holds is skipped, one that comes after it
   is taken as it is, and any other is merged with a fixed author and date,
   so every machine makes the same commit. Its message lists the pins
   (`Shuyi-Pins:`, each branch and commit), so a second run finds the checkout there and touches no
   file. A plain fetch and `--resolve` (the checkout that is there, no
   folder added, nothing copied out) both use it. A conflict names the
   files, and leaves the checkout where it was.
4. **`--check [--base <ref>]`** reads the old base pin at the merge base of
   `<ref>` and `HEAD`. It fails a base that moved back, sideways or off the
   private `main`, a pin file whose commit isn't on the branch it is named
   after, and one the base holds already.
5. **`--fold`** moves the base along the private `main`'s own line as long
   as each commit came with a pin file of this project, and deletes the pin
   files the new base holds. It stops before any other commit: the
   project's `main` may not have the code for it. A merge counts as such a
   commit when its files aren't what git's own merge of its two parents
   gives (`git show --remerge-diff`, git 2.35).
6. **The template's action** checks the base out with its own quiet `git`,
   not actions/checkout, which lists every branch and tag it fetches and
   the commit's subject in the public log. When there are
   pin files it fetches every branch's history, installs `shuyi-cli` with
   `cargo install` from the source and version `Cargo.lock` pins, and runs
   `private-assets --resolve` with the key in that step alone. It never
   runs `cargo shuyi`, whose program embeds the files not there yet. It
   runs through `scripts/gate.sh` (ADR-0282): a conflict names private
   files, and the log is public.
7. **`private-fold.yml`** runs after a push to `main` that changes the pin
   files. It folds, commits and pushes with the workflow's own token.

## Consequences

- Several changes to the private files are open at once, and merge in any
  order. The game's CI tests a change before its private branch is merged.
- The private pull request must be merged with a merge commit. A squash
  leaves the pin on no branch, and is folded by hand (`--pin`).
- Each CI job that checks the files out builds `shuyi` while a change is in
  flight: some minutes. With no pin file, nothing is built.
- The fold's push starts no CI, as GitHub does for a workflow's token. It
  changes no file the game is built from.
- Two changes merged close together were each tested without the other;
  only `main` tests them together.

## Alternatives considered

- **A shell script in the action**, as the game has: no build in CI, but a
  second copy of the merge's rules to keep in step.
- **Download the engine's released `shuyi`.** Faster, but a game pinned to
  a commit has no release, so both ways would be needed.
- **Fold to the private `main`'s head**, as the game does. It would bring
  in a change whose code isn't merged.
- **`git merge-tree`**, which merges with no checkout: it needs git 2.38,
  and Valve's sniper image, which builds the Linux package, is Debian 11.
