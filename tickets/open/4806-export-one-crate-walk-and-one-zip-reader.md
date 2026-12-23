---
id: "4806"
title: "shuyi-cli's export has one way to list a build's crates, one zip reader and one walk for the features it refuses"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4806 — shuyi-cli's export has one way to list a build's crates, one zip reader and one walk for the features it refuses

## Context

The audit of 2026-12-22 found three pieces of `crates/cli/src` written
twice. In two of them no program calls the second copy: only tests do.

- **The old crate walk.** Ticket 3305 (done) made `NOTICES.txt` list what
  Cargo really builds: `notices::built_crates` asks `cargo tree`. The
  function it replaced stayed. `pub fn crates` (`notices.rs:275`) and
  `crates_of` (`:472`), with the types `Resolve`, `Node`, `Dep` and
  `DepKind` (`:449-469`) and `Metadata`'s `resolve` field, have no caller
  outside `notices/tests.rs`. A search of every `.rs` file in `crates/`
  found none: `web.rs`, `export.rs`, `export/playdate.rs` and xtask call
  `built_crates`. The old walk still gives the answer 3305 fixed (it lists
  crates of default features the build turned off), and it is public with a
  doc comment that reads as the one to use. `built_of` parses the whole
  `resolve` graph only to fill that field.
- **The second zip reader.** `export::archive::zip_names`
  (`archive.rs:141`) reads a zip's central directory for its names. Only
  tests call it (`archive.rs`, `export/tests.rs:474, 505, 647, 717`). It
  indexes the bytes with no bounds check, where `read_zip` (`:181`), which
  the product uses through `archive::read`, checks each read. So the tests
  of a package's contents don't go through the reader that ships.
- **Two copies of one walk.** `live_link::violations` (`live_link.rs:198`)
  and `unwanted` (`:240`) both keep the path to each package, look for
  features that are on, and skip one already found. Their results,
  `Violation` and `Unwanted`, have the same three fields. `refusal`
  (`:318`) and `edition_refusal` (`:272`) build the same message with other
  opening and closing words.

These are public items of `shuyi-cli`, so removing them is a break. It is
cheapest while no release has been published.

## Nick input

None.

## Scope

**In:**
- `notices::crates`, `crates_of`, `Resolve`, `Node`, `Dep`, `DepKind`,
  `Metadata::resolve` and the `HashMap` import go. The doc links to
  `crates` on `engine_files`, `built_crates` and `Metadata` are rewritten.
- `archive::zip_names` goes. Tests take the names from `archive::read`.
- One `live_link::Found { package: String, feature: String, path:
  Vec<String> }` (`#[non_exhaustive]`) replaces `Violation` and
  `Unwanted`. One private walk and one private message builder serve both
  lists. `violations` and `unwanted` keep their names and arguments.
- Every refusal's text stays the same, byte for byte.

**Out (do not do):**
- `write`, `write_bytes`, `copy` and `place_program` in `export.rs` and
  `export/desktop.rs`: pairs of three to ten lines whose errors differ.
- `package_and_program` and `version_of`: their two errors say different
  things to the reader, on purpose.
- What `built_crates` lists and what `NOTICES.txt` says.

About 130 lines fewer, counted from the code: 67 in `notices.rs`, 27 in
`archive.rs`, and an estimated 45 in `live_link.rs`.

## Implementation steps

1. Search the game for `notices::crates`, `zip_names`,
   `live_link::Violation` and `live_link::Unwanted` (`gh search code --repo
   ibasho-corp/visions-of-shuyi '<name>'`) and write what it finds in the
   completion notes. This was not checked when the ticket was written.
2. `notices/tests.rs`: `fixture` (line 32) builds its works with
   `built_of(&json, "game-web", &built)`, where `built` is a fixed set of
   names and versions: `game-web` 0.1.0, `the-rules` 0.1.0, `lib-a` 1.2.0,
   `old-b` 0.2.8, `odd-e` 0.3.0. The tests of license files, written texts
   and rendering then pass unchanged.
3. Delete the walk's own test (line 70). Move its checks of `lib-a`'s
   version, license and source, of `old-b`'s crates.io address and of the
   section into `a_resolved_tree_maps_to_the_notices_of_its_crates_and_no_other`.
4. The three tests on Hello, Grid (lines 250, 283 and 495) run 11 cargo
   processes today: 7 `cargo metadata` through `crates`, and two
   `built_crates` of two processes each. Give them one `built_crates`
   result a target, kept in a `LazyLock`. Keep every assertion about what
   is listed and left out (`insta`, `autocfg`, `quad-snd`, `audrey`). Drop
   the comparison with the old graph, the only thing it was used for. A
   feature the package lacks must still be an error naming cargo's own.
5. Delete the dead code in `notices.rs`, and the `resolve` part of
   `notices/metadata.json`.
6. `export/tests.rs` and `archive.rs`'s tests: read the names with
   `archive::read(path, limit)`. "Not a zip" becomes a file with those
   bytes, and stays an error. Delete `zip_names`.
7. `live_link.rs`: write `fn turned_on<'a>(nodes: &'a [Node], asked: impl
   Fn(&Node) -> Vec<&'a str>) -> Vec<Found>`, which keeps the path, tests
   `node.features` and skips a package and feature already found.
   `violations` asks for the `DEBUG_FEATURES` that `watched` allows, in
   their order; `unwanted` for the names of `never` that are this node's.
   Write `fn told(opening, nodes, found, closing)` for the two messages; a
   debug feature's line also has `what(feature)` after its name.
8. Write the `Breaking:` lines and one `migration` block for each removed
   item (`tickets/README.md`, *Breaking changes*): `notices::crates` to
   `notices::built_crates`; `archive::zip_names` to `archive::read`;
   `Violation` and `Unwanted` to `Found`.

## Acceptance criteria

- [ ] `rg -n "fn crates_of|fn zip_names|struct (Resolve|Dep|DepKind|Violation|Unwanted)\b" crates/cli/src`
      finds nothing.
- [ ] `NOTICES.txt`'s snapshot and every refusal text in
      `live_link/tests.rs` and `export/tests/editions.rs` are unchanged.
- [ ] The tests of a package's contents read it through `archive::read`.
- [ ] Guard: the exact-list tests stay
      (`a_build_without_its_defaults_lists_no_crate_only_a_default_feature_brings`
      among them), so a second, wrong way to list crates can't return
      behind `built_crates` unseen.
- [ ] `cargo doc -p shuyi-cli` with `RUSTDOCFLAGS="-D warnings"` passes
      (the removed links).
- [ ] The notes have the lines removed and added, the `Breaking:` lines
      and their `migration` blocks.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the moved assertions of step 3; `turned_on` through the existing
  tests of `violations` and `unwanted`, with `Found` in their expected
  values.
- Snapshot: `notices_txt`, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
