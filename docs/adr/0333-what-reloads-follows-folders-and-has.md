# ADR-0333: A value that reloads follows the folders it listed and the files it asked about

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 3894 (this), 3891 (content as parts), 2220 (`Hot`),
  3865 (the same for the short path)
- **Extends:** ADR-0071 §3 (the folders a decode listed and the files it
  asked `Bundle::has` about, beside the files it asked for); ADR-0322 §5
  (the same for a part)
- **Governs:** `crates/assets/src/bundle.rs`, `crates/assets/src/hot.rs`,
  `crates/assets/src/content_parts/reload.rs`

## Context

- `Hot<T>` and `Loaded::reload` followed the paths asked of
  `Bundle::bytes`, found or not.
- A loader that lists a folder (`files_in`, `files_under`, `load_each`)
  never asks for a file that isn't there yet, and one that asks
  `Bundle::has` first asks for no bytes. So a map added to `maps/`, or an
  optional file that appeared, was read only after a restart.

## Decision

- The per-thread read log (`Reads` in `bundle.rs`) also notes each folder
  listed, with whether the folders below it were, and each path
  `Bundle::has` was asked about, there or not.
- `Reads::touched_by(changed)` is the one question, asked by
  `Hot::refresh` and `Loaded::reload`: is a changed path one asked for,
  one asked about, or inside a listed folder? What is inside is decided by
  the function that lists (`is_inside`), so the two can't differ.
- Any change inside a listed folder counts, not only a new file.
- `bundle::recording` and `bundle::watch` are about bytes read, and hear
  of neither. `Hot::reads` still gives the files asked for alone.

## Consequences

- A file added to a folder a game's loader lists shows as the game runs,
  with no code of the game's.
- A value that lists the whole bundle is read again at every change. It
  should list the folder it needs.
- A file that was listed and not read reloads the value when it changes,
  for nothing but the time it takes.
- `BasicData::reload` keeps its own rule for its languages, themes and
  fonts, as it is built on `bundle::recording`: 3865.

## Alternatives considered

- **Only paths that weren't in the listing.** It spares the reload of the
  third consequence, but keeps every listing's paths beside the folder.
- **`has` noted only when it answers no.** A second rule to explain, to
  save a path in a set.
- **`recording` giving the folders too.** Its callers want the files a
  load found, and would have to leave the folders out again.
