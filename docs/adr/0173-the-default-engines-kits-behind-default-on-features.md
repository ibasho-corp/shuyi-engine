# ADR-0173: The default engine's kits: parts of a default crate that some games don't use sit behind a default-on feature, forwarded by `shuyi`

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 3520 (this: the grid kit, dialogue, cinematics
  and bots behind features), 2003 (the modules), 2005 (the first
  release), 3438 (the domain preludes)
- **Amends:** ADR-0009 §1 (what the default engine holds; a part of a
  default crate that some games don't use sits behind a default-on feature)
- **Governs:** `crates/ui/Cargo.toml`, `crates/core/Cargo.toml`,
  `crates/xtask/src/modules.rs`, `docs/modules.ron`,
  `crates/platform/Cargo.toml`, `crates/shuyi/Cargo.toml`

## Context

ADR-0009 §1 says a part is a module "when a game that doesn't use it
would still pay for it", and "when in doubt, it is a module". It also
kept what the accepted ADRs had already put in the default crates:
"This ADR doesn't move anything." Ticket 2003 built the modules and left
the default crates as they were. So the first game's genre kits are
compiled into every game:

- `shuyi_ui::grid`, the tactics kit's grid map: about 10,000 lines;
- `shuyi_ui::dialogue`, `.dlg` scenes played a text box at a time, and
  the writer's preview: about 4,900;
- `shuyi_ui::cinematic`, a timeline of shots: about 850;
- `shuyi_core::bots` and `shuyi_core::threat`, the bots and the tiles a
  piece can strike: about 8,200.

A real-time puzzle game pays for all of it in compile time, in the API
it reads (the docs, an agent's context) and in tactics words met first.
After the first release (2005), moving any of them out is a break.

Moving a kit into a crate of its own changes every path: the grid kit
and dialogue use `shuyi-ui`'s frame, `Ctx` and screens, so such a crate
sits on top of `shuyi-ui`. A cargo feature that is on by default keeps
every path and costs a game that keeps the defaults nothing.

## Decision

1. **A part of a default crate that some kinds of game don't use sits
   behind a cargo feature of that crate, on by default.** The feature is
   named for the part (`grid`, `dialogue`, `cinematic`, `bots`); its
   code is the part's module, behind `#[cfg(feature = "…")]`, with its
   re-exports and its items in the preludes.
   - It builds without `std` where its crate does (the `no-std` gate
     builds each kit for the Playdate's target).
   - Its tests run with its crate's: the crate's dev-dependency on
     itself names it.
   - The crate builds, warnings denied, with it off (the `modules`
     gate), and its docs link to another kit only through a
     `cfg_attr` doc or in plain text.
   - A general helper a kit had is moved out of it to the crate's general
     module, and keeps its old path as a re-export under the kit's
     feature (`cinematic::millis` is `ease::millis`).
2. **A crate whose code uses another's kit has a feature of the same
   name that turns it on**, since a crate can't test another's feature:
   `shuyi-platform`'s `grid`, `dialogue` and `bots` (its preludes'
   domains and `BasicGame`'s dialogue preview).
3. **`shuyi` forwards each kit's feature** to the crates and has it in
   its `default`. They are the default engine's, no modules: they have
   no crate and no row in `docs/modules.md`, and `cargo xtask
   check-modules` knows them (`ENGINE_FEATURES`). A game that keeps
   `shuyi`'s defaults sees nothing change; one that turns them off names
   the kits it uses.
4. **The kits so far:**

   | Feature | Crate | What it holds |
   | ------- | ----- | ------------- |
   | `bots` | `shuyi-core`, `shuyi-platform` | `bots`, `threat`; their items in `shuyi_core::prelude` and `shuyi::prelude::test` |
   | `grid` | `shuyi-ui`, `shuyi-platform` | `grid`; `shuyi::prelude::grid` |
   | `dialogue` | `shuyi-ui`, `shuyi-platform` | `dialogue`; `BasicGame::preview_start` and the rest of the preview |
   | `cinematic` | `shuyi-ui` | `cinematic`; the debug screens' scene camera, which pans as a shot does |

5. **A new such part gets its feature when it arrives**, in the ticket
   that adds it, with its lines in the `no-std` and `modules` gates and
   in `API_CRATES` (ADR-0038).
6. **Moving a kit into a crate of its own** (a module, ADR-0009 §1)
   stays a later choice, with its own ADR: every path changes.

## Consequences

- A game that doesn't use a kit compiles less, and its own docs and its
  agent see fewer names. The source is the same size.
- A crate that names `shuyi-core`, `shuyi-ui`, `shuyi-platform` or
  `shuyi` with `default-features = false` loses the kits until it names
  their features: a break, written in 3520's notes, and the game's pin
  move names them.
- The gates grow: two `no_std` builds and seven `cargo check`s.
- Each kit is a `cfg` to keep right: an import used only by one kit, a
  doc link from one kit to another. The `modules` gate finds both.
- `cargo doc` of a crate with a kit off has no kit pages; docs.rs shows
  the defaults.

## Alternatives considered

- **A module crate for each kit now** (`shuyi-grid`, `shuyi-dialogue`):
  the cleanest end state, but every path a game names changes, the kits
  sit on `shuyi-ui`'s `Ctx` and screens, and the split is weeks of work
  before the first release. §6 keeps it open.
- **Off-by-default features**: a new game would have to know the kits
  before it found them, and every template and guide would name them.
  On by default costs a game that keeps the defaults nothing.
- **Leave the kits as they are**: after the first release, putting them
  behind a feature is itself a break for every game that turned the
  defaults off.
