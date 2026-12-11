# ADR-0192: The extension traits share the engine's one version, and an outside module states the engine versions it builds with

- **Status:** Accepted
- **Date:** 2026-12-03
- **Related tickets:** 3518 (this, and its outside module), 2005 (the
  first release and its version policy), 2028 (one version for every
  crate, checked against crates.io), 2526 (outside modules in `shuyi
  add`), 2552 (`shuyi module new`), 3335 (an outside exporter's
  protocol), 3284, 3285, 3595, 3811, 3812 (the friction 3518 found)
- **Extends:** ADR-0009 §4 (*All crates share one workspace version until
  1.0*: outside modules build against that one version; outside modules
  build against the one version, and say which in their `shuyi`
  requirement), ADR-0040 (the `Module` trait; how the extension traits are
  versioned), ADR-0041 §2 (a module's metadata; a module's engine versions
  are its `shuyi` requirement, not a metadata field)
- **Governs:** `tools/outside-module/`, `crates/xtask/src/api.rs`

## Context

Outside crates join the engine through a handful of traits, the
**extension traits**:

| Trait | Where | Its signature names |
| --- | --- | --- |
| `Module<G>` | `shuyi-ui` (`module.rs`) | `Ctx<G>`, `GlyphBuffer`, `Install<G>` |
| `Hook` | `shuyi-ui` (`module.rs`) | an enum, `#[non_exhaustive]` |
| `Install<G>` | `shuyi-ui` (`module.rs`) | `Ctx<G>`, `DebugEntry<G>` |
| `DebugEntry<G>` | `shuyi-ui` (`debug.rs`) | `Ctx<G>`, `Transition<G>` |
| `AssetKind` | `shuyi-assets` (`format.rs`) | nothing |
| `Format`, `TextFormat` | `shuyi-assets` (`format.rs`) | `AssetPath`, `DecodeCx` (with `Bundle`), `ContentError` |
| `ImportSettings` | `shuyi-assets` (`import_settings.rs`) | serde's `DeserializeOwned` |
| `Platform` | `shuyi-platform` (`platform.rs`) | `Frame`, `DisplayInfo`, `RawInputEvent`, the storage and audio traits |
| `Exporter` | `shuyi-cli` (`export.rs`) | `ExportCx`, `Host`, `InCi` |

`Exporter`'s outside form, a program the CLI runs, has its own protocol
version (`PROTOCOL = 1`, 3335); this ADR versions the trait.

Every crate of the engine has one version (`version.workspace = true`,
`0.1.0` today), the crates pin each other exactly (`=0.1.0`, ADR-0152),
and 2005 and 2028 plan to keep it so: a break anywhere raises the one
0.x minor. An outside module that names `Module` names `shuyi-ui`'s
version, so a break in any engine crate makes every outside module
incompatible until its author publishes again. Bevy lives this way:
most of its third-party plugins break on each minor, and their READMEs
keep tables of the engine versions they build with.

3518 asked whether to put the extension traits in a crate of their own
with a semver track of its own (`shuyi-ext`), breaking less often than
the engine, or to keep one version and have each outside module say
which engine versions it builds with. Splitting the traits after the
first release would itself be a break, so the choice is made now.

3518 built an outside module (`tools/outside-module/probe-module`,
crate `shuyi-probe`) and a game that installs it (`probe-game`), in a
workspace of their own that names the engine by its git URL, and kept
CI building them. What it met, its *friction list*:

1. The debug screens couldn't be found by type: `DebugMenuScreen` had no
   `as_any`, so a test read the menu as cells. Fixed in 3518.
2. A debug entry is made by a `fn` pointer, and a short-path game's
   modules by a `fn()` that gets nothing, so neither can carry what the
   game loaded (3284, a break, MVP).
3. A game on the short path has no debug menu for a module's entries
   (3285).
4. A game on the short path can't add a module's formats or import
   settings, and its bake refuses their sections (3811).
5. An unsorted hand-written table layer reads as missing files (3812).
6. The extension API is under five paths, and a game's tests name
   `shuyi-platform` for the Harness (3595).

None of these is about versioning, and that is the finding which
decides it: **every friction point was in a type the traits' signatures
name, not in a trait.** `Module` was fine; `Ctx`, the debug menu, the
short path's `BasicGame` and the `Bundle` were where the gaps were, and
they are the types that change most.

## Decision

### 1. One version for every crate, the extension traits included

The extension traits stay where they are, in the crates whose types
their signatures name, under the one workspace version of ADR-0009 §4
and 2005's version policy. A change to an extension trait, or to a type
in its signature, is a break like any other: a `Breaking:` line and a
`migration` block (ADR-0038, 2804), and the one 0.x minor rises at the
release (2028). No crate of extension traits is made.

### 2. An outside module states the engine versions it builds with

- **In its manifest, through its dependency.** An outside module
  depends on `shuyi` (the front door, ADR-0009 §6), with its default
  features off, and its version requirement is the statement: `shuyi =
  { version = "0.3", default-features = false }` builds with every
  0.3.x. It names no other engine crate in `[dependencies]`: the
  front door re-exports them, and the exact pins between the engine's
  crates (ADR-0152) keep them one version. A module that must name one
  (a feature `shuyi` doesn't forward) gives it the same requirement.
  No field of `[package.metadata.shuyi]` repeats it: cargo enforces the
  requirement, and a second copy would drift from it.
- **In its README, as a table** under a heading *Engine versions*: each
  version of the module and the engine versions it builds with, newest
  first. `tools/outside-module/probe-module/README.md` is the shape.
- **Before the first release** a module names the engine by its git
  URL, and its table names engine revisions.

`shuyi add` of an outside module (2526) refuses, before it changes the
game, a module whose engine would be a second copy beside the game's. A
second copy is the failure: two `shuyi-ui`s make two `Module` traits,
and the compiler's error names neither version. Cargo keeps packages of
different sources apart even at one version, so `add` compares both,
from `cargo metadata` of the game with the module added:

- **the source:** the module's `shuyi` must resolve to the package the
  game's `shuyi` resolves to: the same registry, or the same git URL at
  the same revision. A module that names the engine by git while the
  game takes it from crates.io (or the other way round), or by git at
  another revision, is refused, naming both sources;
- **the version:** a registry module's requirement must hold the game's
  engine version, or it is refused naming the module's README table.

`add` doesn't unify the sources for the game (a `[patch]` it writes
would hide which engine the module was tested with). Before the first
release every module names the engine by git, so a module is added only
at the revision the game pins; its author moves the module's revision
when the game's pin moves, and its README table says which revisions
it was built with. A game's own `[patch]` that points both at one
checkout, as `tools/outside-module`'s CI step does, is the game's
choice, and `add` reads the result.

### 3. What keeps the cost of a break low

One version means every engine break reaches every outside module. Three
things keep that rarer and cheaper than Bevy's:

- the traits' surfaces stay small, and the types in them grow without
  breaking: `#[non_exhaustive]` and constructors (ADR-0039), as `Hook`
  and `InstalledModule` are;
- the extension API's breaks found before the release go in before it:
  a friction ticket that breaks the API is MVP and in 2005's
  `blocked_by` (Nick's rule of 2026-11-14, 3518);
- CI builds the probe module against each commit (`modules` job), so a
  change that an outside module trips on is seen in its PR, which then
  writes the `Breaking:` line an author reads.

### 4. When to look again

At 1.0, or if the probe module or the first real outside modules break
on most minors for changes that never touched their traits, a crate of
extension traits is weighed again, with the traits' signatures moved
onto types that crate owns (a context the module sees through a trait
object, not `Ctx<G>`). That is a redesign, not a move, and a new ADR.

## Consequences

- An outside module's author reads one number: the engine's. Its README
  table and its `shuyi` requirement say the same thing.
- Each 0.x minor of the engine breaks every outside module's build
  until its author raises the requirement, even when nothing it uses
  changed. Usually that is a one-line change, re-published.
- 2005's version-policy ADR cites this one and keeps one version
  (2005's scope says so).
- 2526 reads the module's `shuyi` requirement; no metadata field is
  added for it.
- `tools/outside-module/` stays in the repository as a CI check, never
  published.

## Alternatives considered

- **A crate of extension traits (`shuyi-ext`) with its own semver
  track**, the old paths kept as `pub use`. It lost because it would
  promise a stability it can't keep: `Module` names `Ctx<G>` and
  `GlyphBuffer`, `Format` names `Bundle` and `ContentError`, `Platform`
  names `Frame`, and a crate whose public signatures name another
  crate's types must break when that crate's version does (cargo sees
  two `Ctx`s as two types). The split crate would rise with the engine
  anyway, while adding a crate, a `tools/layers.ron` line and two paths
  to every trait. Every friction point 3518 found was in those named
  types, so the split would have stopped none of them.
- **Only the format traits in a crate of their own** (`AssetKind`,
  `Format`, `TextFormat`, `ImportSettings` sit low, in `shuyi-assets`).
  `ImportSettings` names only serde, and `AssetKind` nothing, but
  `Format` names `DecodeCx`, which holds a `Bundle`, and an
  outside module that adds a format also installs a `Module` (the
  probe does both), so it would still follow the engine's version.
- **A version range in `[package.metadata.shuyi]`** (`engine =
  ">=0.3, <0.5"`). It lost to the dependency's requirement, which cargo
  already enforces and which can't disagree with the build.
