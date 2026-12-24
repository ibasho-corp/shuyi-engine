# ADR-0261: A `shuyi` knows which build it is, a new game names that engine, and the front door's package carries the module catalog

- **Status:** Accepted
- **Date:** 2026-12-23
- **Related tickets:** 4249 (this), 2005 (the first release), 4247 (the
  packages), 4575 (the reader of `created_with`), 2526 (outside modules)
- **Amends:** ADR-0041 §4 (where the catalog comes from when the engine is
  no checkout); ADR-0013 §2 (`created_with` also keeps the engine and the
  names)
- **Extends:** ADR-0258 §2 (`package-files` also fills `shuyi`'s package);
  ADR-0251 §1 (a rehearsal builds the released form, and `installs` builds a
  game from crates.io)
- **Governs:** `crates/cli/build/released.rs`, `crates/cli/build.rs`,
  `crates/cli/src/catalog.rs`, `crates/cli/src/contract/new.rs`,
  `crates/shuyi/Cargo.toml`, `crates/xtask/src/package_files.rs`,
  `scripts/check-new-game.sh`, `.github/workflows/binaries.yml`

## Context

After the first release a new game should name the engine by version. The
program has to know that it is a release's, and its version can't say so:
the version moves only at a release (ADR-0152 §5), so `main` keeps the last
one's. The prebuilt archives are built from a checkout of the tag, exactly
as a build of `main` is.

`shuyi modules` and `shuyi add` read the engine's checkout (ADR-0041 §4). A
crate from crates.io is alone in its folder. `cargo metadata` names a
module's package only when its feature is on, so the modules a game could
still turn on can't be found from what cargo resolved.

## Decision

1. **The build script says which build it is,** in two compile-time values:
   the version it was released as, or none, and the commit.
   `crates/cli/build/released.rs` decides, as a pure function:
   - in a crate's package, a release at `.cargo_vcs_info.json`'s
     `git.sha1`. Its dirty mark is ignored, since the copies of ADR-0258
     set it. A package with no commit doesn't compile;
   - with `SHUYI_RELEASE_COMMIT` set, a release at that commit.
     `binaries.yml` alone sets it: for a tag, for a run asked for the
     `released` form, and on a pull request;
   - anything else is `main`, `cargo install --git --tag` too. Its commit is
     known only in a checkout cargo fetched (`.cargo-ok`), which never
     moves. A person's checkout does, and the script doesn't run at each
     commit.
2. **`Engine`'s default is that engine.** `Engine::Release` holds a version
   and its tag's commit. It writes `shuyi = "<version>"`, the docs at
   `v<x.y>` and at the tag, and the commit in a workflow's `uses:`. The
   version is a requirement, not an exact pin: cargo may pick a later
   compatible release, and the game's `Cargo.lock` records the one it
   picked. The commit is exact. The
   other engines are asked for by name: `--engine-main`, `--engine-rev`,
   `--engine-path`, `--engine-release <version>@<commit>`. `new`'s printed
   command always names one, since another `shuyi`'s default is another
   engine.
3. **`created_with` keeps the engine, the name, the id and the saves'
   folder** the files were filled with. All four are optional to read. An
   engine older than them refuses the whole `shuyi.ron`, so `new` leaves
   them out, and says so, for a checkout whose reader lacks them and for a
   commit that isn't the `shuyi`'s own, whose reader it can't know.
4. **`shuyi`'s package carries the catalog,** in `.package/`, laid out as a
   checkout is: `docs/modules.ron`, each module's `README.md`, `skill/` and
   manifest under `crates/`, and its skill under `skills/`. The manifest is
   called `package.toml`, as cargo leaves out a folder that holds a
   `Cargo.toml`. `cargo xtask package-files` writes it, and git ignores it.
   `engine_root` answers that folder when no checkout is around the `shuyi`
   crate cargo resolved for the game's own dependency (another crate may
   bring another), and `Catalog::read` reads both. A checkout's own
   copy may be stale, and is never read.
5. **The released form is checked before the publish.**
   `scripts/check-new-game.sh` holds a new game to the engine its `shuyi`
   is: in CI for the packaged `shuyi`, and in `binaries.yml`'s `install` job
   for the archive, on each system. A test in CI's `checks` job runs `new`,
   `modules` and `add` with a folder of the packages in place of crates.io
   and no network.

## Consequences

- A person who installs a release gets games on that release. One who builds
  `main` gets games on `main`, as before.
- A new module needs nothing here: `package-files` finds it by its metadata.
- `cargo package -p shuyi` by hand needs `cargo xtask package-files` and
  `--allow-dirty`. Without them the package holds no catalog, which
  `scripts/check-packaged-shuyi.sh` fails in CI.
- An archive of a rehearsal makes games that name a version nobody can
  download. It stays in a draft, which is deleted once read.
- The catalog adds about 55 KB, unpacked, to `shuyi`'s package, and
  nothing to a game.

## Alternatives considered

- **Asking crates.io whether the version is out.** `new` would need the
  network, and the archives are built before the publish.
- **Reading each module's own package.** One that is off isn't in the
  resolved graph, and fetching it would need the network and guess at
  cargo's cache.
- **The catalog embedded in `shuyi-cli`.** A `shuyi` of another version than
  the game's engine would answer with its own modules, which ADR-0041
  already refused.
- **A release's version alone in `Engine`,** with the tag's name in
  `uses:`. `check-pins` asks for 40 digits, and a tag can move.
