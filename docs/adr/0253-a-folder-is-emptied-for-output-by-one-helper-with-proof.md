# ADR-0253: A folder is emptied for a run's output by one helper, with the run's proof that it made it

- **Status:** Accepted
- **Date:** 2026-12-22
- **Related tickets:** 4077, 3761
- **Governs:** `crates/cli/src/`

## Context

`shuyi bake --audio <folder>` removed whatever folder it was given: `.`
deleted the game. It did so before it looked at its other arguments, and
with `--check`. Three other places emptied a folder someone names
(`reveal`'s `out`, `web.dist`, a `private_assets` copy's `to`), each with
its own rule or none. 3761's `contract::paths::inside` asks where a path
leads, which says nothing of what is already there.

## Decision

A run that empties a folder someone names for its output uses
`contract::paths::readied`, or asks `contract::paths::emptiable` first,
which removes nothing. Both refuse a folder that is or holds the project,
one that is or holds a `.git` or a `Cargo.toml`, a file, and a folder
with files in it that the caller's proof doesn't claim. They refuse a path
that goes into a link and back out with `..` too: a system that follows the
link reads it as another folder than the one the check would look at. An
empty folder is kept, not removed and made again. A run that writes a tree
it will later replace (the web build, a `private_assets` copy) refuses one
that holds a `.git` or a `Cargo.toml` before it writes it.

The proof is the caller's:

- `bake --audio` writes `.shuyi-bake-audio` in its folder;
- `reveal` reads its kit's manifest;
- `web.dist` and a `private_assets` copy's `to` ask none: what they write
  is what the game ships, with no room for a marker, and their folders
  are named in `shuyi.ron`, not typed for one run.

Nothing is removed until the arguments are checked, and a check removes
nothing.

A test lists each file of `crates/cli/src` that calls `remove_dir_all`,
with how many times and why it can't remove a maker's files, and fails on
any other.

## Consequences

- A new output folder has its refusals without writing them.
- A new `remove_dir_all` fails the test until it is listed or goes
  through the helper.
- An audio folder made before the marker is refused once.
- `web.dist` and a copy's `to` are still emptied of files a person added
  to them by hand.

## Alternatives considered

- **Refuse a path outside the project** — `.` and `src` are inside it, and
  a person may name a folder outside on the command line.
- **Remove only the files the last bake listed** — a list to keep and trust,
  and the two folders that ship as they are would need one too.
- **A marker everywhere** — it would ship in the web build and the copies,
  and every folder made before it would be refused.
