# ADR-0195: Before a crate's first release, every exhaustive type is under ADR-0039 or argued, and no rename keeps an alias

- **Status:** Accepted
- **Date:** 2026-12-03
- **Related tickets:** 3556 (this), 2096 (the exhaustive list), 3503 (the
  constructor check), 3442 (the US spellings), 2005 (the first release)
- **Amends:**
  [ADR-0039](0039-public-types-that-can-grow-non-exhaustive-config-and-views-with-constructors-plain-values-left-open.md)
  (*When* and *How it is held*: the `open` kind, and which constructors the
  check reads; every exhaustive type moved or argued before a crate's first
  release, the `open` kind gone, the constructor check wider) and
  [ADR-0170](0170-identifiers-spelled-the-us-way.md) §2 (a rename before the
  first release keeps no alias)
- **Governs:** `tools/exhaustive.ron`, `crates/xtask/src/api/exhaustive.rs`,
  `crates/xtask/src/api/constructors.rs`, `tools/constructors.ron`

## Context

ADR-0039's *When* moved a type under it in the PR that next grows it.
Before a crate's first release only the types *an open ticket plans to
grow* moved at once (2082 to 2086), under Nick's decision of 2026-11-14
that a release brings no run of breaking versions (quoted in 2005's
Context). 2096 made `cargo xtask api` hold every exhaustive public struct
and enum to `tools/exhaustive.ron`, under a kind, and called the rest
`open`: may grow, hasn't moved, moves in the PR that grows it.

The retro of PRs #489 to #680 (2026-11-28, *public API*, problems 1 and
2) counted 350 `open` paths, 258 type names, at `b5f697ce`: the
contract's answers (`DocsOutput`, `DoctorOutput`, …), errors and
problems (`PackError`, `LoadError`, `BindError`, …), and about 20 types
added after ADR-0039 but before 2096's check existed. Each of those that
ships in 0.1 exhaustive makes its first new field or variant a major
version of its crate: the run of breaking versions the decision rules
out.

The same retro found that 3503's constructor check (ADR-0151) read only a
`pub fn` of a `#[non_exhaustive]` type that returns `Self`. Two kinds of
constructor escaped it:

- one that returns `Result<Self, _>` or `Option<Self>`:
  `PcmFormat::new(rate: u32, channels: u32, limits)`,
  `LoopRegion::new(start_ms: u32, end_ms: u32)`;
- one of a type with private fields (ADR-0039 kind 8, listed `private`),
  which is not `#[non_exhaustive]` but is built only through its
  functions: `Samples::new(rate: u32, channels: u32, samples)`,
  `Grid::from_cells(width: u16, height: u16, cells)`.

ADR-0170 kept each of 3442's old UK names one release as a
`#[deprecated]` alias. Nothing is released yet, so an alias protects no
game but ours, which pins by git and reads a `Breaking:` line and a
`migration` block at its pin move: the alias would ship in 0.1 only to
be removed in 0.2.

## Decision

1. **Every exhaustive type is under ADR-0039 or argued, before its
   crate's first release.** ADR-0039's *When* no longer waits for the PR
   that grows a type, nor for a ticket that plans to. Before a crate's
   first release, each of its exhaustive public structs and enums is
   either:
   - **moved:** `#[non_exhaustive]` with a constructor that takes no two
     neighbouring numbers (ADR-0151), or private fields with `#[must_use]`
     setters (kind 8); or
   - **argued:** listed in `tools/exhaustive.ron` as `plain`, `closed` or
     `private`, with a `//` comment above its line that says why it can't
     grow, in words a reader can check (its fields are its whole meaning;
     the set is closed; no game builds it).

   Errors, outputs, events, problems and the contract's answers move:
   each grows whenever a new way to fail, or a new thing to say, is
   found.
2. **The `open` kind goes.** Once every crate's `open` list is empty,
   `crates/xtask/src/api/exhaustive.rs` refuses an `open` key in the
   head's file, and its header and this ADR's neighbour (ADR-0039's *How
   it is held*) name three kinds. It still reads a base's file that has
   one, until the base has none.
3. **The constructor check reads more.** `cargo xtask api`
   (`crates/xtask/src/api/constructors.rs`) judges a `pub fn` with no
   receiver of a `#[non_exhaustive]` type **or of a type
   `tools/exhaustive.ron` lists as `private`** (read with
   `exhaustive.rs`'s parser), that returns **`Self`, `Result<Self, _>`
   or `Option<Self>`** (or the same with the type's own path, or any
   `Result` alias). The rest of ADR-0151 holds: two neighbouring
   integers, floats or tuples of one type fail it unless
   `tools/constructors.ron` lists the path with why.
4. **Before the first release, a rename keeps no alias.** ADR-0170 §2's
   one release of `#[deprecated]` alias starts with the first release: a
   rename before it is a `Breaking:` line and a `migration` block, and
   the old name goes in the same PR. 3442's aliases (`CentreFill`,
   `ColourGroupDef`, `with_centre`, `print_centred`, `centre_x`,
   `centred_on`, `Pan::centre`, `SceneCameraScreen::centre`,
   `NarrationAlign::Centred`, `Scroll::Centred`, `Rule::SharedColour`, the
   preludes' `print_centred` and `print_centred_styled`) go, and so do
   2226's (`lang::ENGLISH`, `LangCode::english`, `Lang::english`). A
   file's keys that read the UK spelling too (`colour:`, `colours:`)
   stay: a file isn't compiled, and ADR-0170 §3 holds.

## Consequences

- No type ships in 0.1 that needs a major version to grow, and no item
  ships deprecated.
- Each moved type is a break at the game's next pin move, with its
  `Breaking:` line and a `migration` block whose `find` is the literal or
  the match a game writes. The game builds some by literal today
  (`Band`, `Tried`, `Factor`, `ImageRect`, `MenuItemView`, …), and its pin
  PR changes those to constructors.
- A type argued `plain`, `closed` or `private` carries its reason in the
  file, where the next reader of the list sees it; an argument that turns
  out wrong is a break after the release, as any exhaustive type's growth
  is.
- The check fails more constructors: each is fixed (a named
  constructor, a `with_<field>`, a type that names the argument) or
  listed with why.
- The work is too large for one PR: 3556 does the check, its findings,
  this ADR and the first crates, and splits the rest one crate a ticket
  (3556's *Split*); the last of them removes the `open` kind (point 2).

## Alternatives considered

- **Keep ADR-0039's *When*** (a type moves in the PR that grows it):
  every `open` type's first field after 0.1 is a major version, the run
  of breaking versions Nick's decision of 2026-11-14 rules out.
- **Argue every `open` type `plain`**: quick, and wrong for the errors,
  events and answers, which grow by design.
- **`#[non_exhaustive]` on every public type, `Pos` and `Dir`
  included**: kinds 1 and 6 lose their literals and their exhaustive
  matches for nothing, against ADR-0039's own decision.
- **Keep 3442's aliases until 0.2** (ADR-0170 as written): 0.1 would
  ship deprecated items whose only user, our game, moves off them at its
  next pin move anyway.
- **Edit ADR-0039 and ADR-0170 in place**, as the ticket first asked: the
  `write-adr` skill keeps an accepted decision's text and records an
  amendment in a new ADR, named on the old ones' `Status:` lines.
