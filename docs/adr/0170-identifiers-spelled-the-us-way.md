# ADR-0170: Identifiers spelled the US way, the UK names kept one release as deprecated aliases, and a spelling check in `api-text`

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 3442 (this), 3438 (the domain preludes, ADR-0161),
  3413 (`cargo xtask api-text`), 2226 (the precedent for a deprecated
  alias)
- **Governs:** `crates/xtask/src/api_text.rs`, `_typos.toml`

## Context

The engine's public names mixed two spellings. `Color`, `EngineColor`,
`ColorSet`, `Colors` and `MapColors` are US, as `std`, `serde` and the
crates a game also uses are. Others were UK: `print_centred` (a function
of `shuyi_ui::screens` and a method of `GlyphBuffer`),
`print_centred_styled`, `centre_x`, `Pan::centre`, `SceneCameraScreen::centre`,
`Camera::centred_on`, the variants `NarrationAlign::Centred`,
`Scroll::Centred` and `onebit::Rule::SharedColour`, and in
`shuyi-assets` `CentreFill`, `NineSlice::centre` and `with_centre`,
`Rim::colour`, `ColourGroupDef` and the `colours` fields of `PartsDef`,
`KindDef` and `Appearance`. The blind-spot audit of 2026-11-23 (*Agent
experience*, candidate 68) found that an agent writes US spellings from
memory: each UK name it misses costs a Rust compile round, the cost
ADR-0161 cut for paths.

The house prose spelling (the docs, the comments, the book) is UK, and
nothing here asks it to change.

## Decision

1. **Identifiers are spelled the US way.** A public item of an engine
   crate (a type, a function, a method, a field, a variant, a constant, a
   module) is named with US spelling: `center`, `color`, `behavior`,
   `normalize`, `initialize`, `favor`, `license`. Prose keeps the house
   spelling, doc comments included: `/// Prints text centred on row y`
   documents `print_centered`. `grey` is a US spelling too, and stays.
2. **A rename keeps the old name one release.** A UK-named item gets its
   US name, and the old name stays as an alias for one release, as 2226
   kept `Lang::english`:
   - a function or a method: a `#[deprecated(note = "renamed …")]`
     function that calls the new one;
   - an enum's variant: a `#[deprecated]` associated `const` of the
     enum, `pub const Centred: Self = Self::Centered;`. The three enums
     derive `PartialEq` and `Eq`, so the constant still matches in a
     pattern, and a `match` that named the old variant compiles with a
     warning;
   - a type: a `#[deprecated]` `pub type` alias;
   - a re-export (`shuyi::prelude`'s `print_centred`,
     `shuyi_ui::frame::slice`'s `CentreFill`): the old item, re-exported
     beside the new.

   Each alias has one `#[expect(deprecated)]` test that compares it with
   its new name, so mutation testing kills its mutants. The alias goes
   after one minor release, as the release policy 2005 writes has it for
   every cheap forwarder.
3. **A field has no alias.** Rust has no second name for a field, so a
   field's rename is a break, with its `Breaking:` line (ADR-0038 §6). A
   field read from a file keeps its key, and reads the US one too:
   `#[serde(rename = "colours", alias = "colors")]`. A file's keys are
   its format's (ADR-0007), so no file and nothing the engine writes
   changes, and an agent that writes `colors:` from memory is not
   refused.
4. **The check.** `cargo xtask api-text --check` (CI's `api` job) fails
   on a public item, not `#[deprecated]`, whose name holds a UK spelling
   of `api_text::UK_SPELLINGS` (`centre`, `centred`, `colour`,
   `behaviour`, `normalise`, `initialise`, `favour`, `licence`), in any
   case: `print_centred`, `SharedColour`, `GIF_COLOURS`. It reads the
   names and the deprecations from rustdoc's JSON (`rustdoc_index`), every
   path an item is reached at, and its message names the US name
   (`us_name`) and this ADR. A word joins the list when a public name
   that the list misses is found.

## Consequences

- An agent that writes `print_centered`, `Scroll::Centered` or
  `Rule::SharedColor` from memory compiles; one that copies old code
  compiles with a warning that names the new name.
- The game (`ibasho-corp/visions-of-shuyi`) calls `print_centred`,
  `centre_x`, `centred_on` and `NarrationAlign`'s variant: it builds at
  its next pin, with a warning at each call, and its pin PR renames them.
- The variants' renames are findings of `cargo-semver-checks`
  (`enum_variant_missing`), though the constant keeps a game's code
  compiling, so they have a `Breaking:` line and a migration block, as
  the fields' renames (`struct_pub_field_missing`) do.
- The check reads each crate's own items: an item of another crate that
  a `pub use` re-exports is that crate's, and checked there.
- A UK spelling the list leaves out (`grey` is right; `catalogue`,
  `honour`, …) passes the check. The list is the words the engine's
  names use or are likely to: it grows when a name needs it.
- Private names, local variables and test names keep whatever spelling
  they have: the check reads the public API alone, and a rename for
  taste is out of scope.

## Alternatives considered

- **UK spelling everywhere** (`Colour`, `EngineColour`): the house
  spelling, and the larger rename (`Color` is in about every skin), and
  against the spelling of `std` and every crate a game also depends on.
- **Rename with no alias**: cheaper, and each old name a compile error
  in the game at its next pin, where a warning costs it nothing.
- **A `#[doc(alias)]` for the UK name** (ADR-0161's way for other
  engines' words): it finds the item in the docs, and doesn't compile
  the agent's code.
- **A check by `typos`** (the repository's spelling gate, `_typos.toml`):
  it reads prose and code alike, and the prose is UK.
