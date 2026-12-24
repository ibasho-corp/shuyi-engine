# ADR-0258: Each crate's package holds what its build reads, and the job with the crates.io token compiles nothing

- **Status:** Accepted
- **Date:** 2026-12-23
- **Related tickets:** 4247, 2005 (the first release), 4249 (`modules` and
  `add` on a crates.io engine), 3091 (`builtin` elsewhere)
- **Amends:** ADR-0152 §3 (the package step compiles every package, and
  `check-publish` holds the metadata, the README and the licenses);
  ADR-0008 §1 (the profiles are in `crates/assets/targets/`); ADR-0060 §1
  (`shuyi-app` reads its profiles from `shuyi-assets`)
- **Extends:** ADR-0251 §1 and §4 (the packages are compiled before the
  token exists, and nothing is compiled beside it)
- **Governs:** `crates/cli/build.rs`, `crates/cli/build/embedded.rs`,
  `crates/xtask/src/package_files.rs`, `crates/xtask/src/publish.rs`,
  `crates/xtask/src/workflows/packages.rs`, `crates/assets/targets/`,
  `scripts/check-packaged-shuyi.sh`, `.github/workflows/release.yml`

## Context

crates.io gets a crate's folder and nothing else. `shuyi-cli` embeds the
template, the skill pack, the Learn pages, the snippets, the tutorial, the
examples' text and seven single files from other folders. `shuyi-app` and
`shuyi-playdate` read target profiles from the repository's root. CI and
the release packaged with `--no-verify`, so nothing had compiled a package.
The first build from one would have been in the job that holds the
crates.io token, with every dependency's build script beside it.

`skills/` has to stay at the root, where the plugin's marketplace entry and
the skill installers read it. So do the site and the examples.

Measured with cargo 1.100.0: `include` packages files git ignores, and
cargo then calls them uncommitted changes, which only `--allow-dirty`
passes. A folder below the crate that holds a `Cargo.toml` is left out of
the package without a word.

## Decision

1. **The target profiles move into `shuyi-assets`,** which owns
   `TargetProfile`: `crates/assets/targets/`, embedded as
   `shuyi_assets::target::BUILTIN` and read by id with `builtin`. The other
   crates read them from there. Messages keep the name `targets/<id>.ron`.
2. **What `shuyi-cli` embeds from outside its folder is copied into
   `crates/cli/.package/`** by `cargo xtask package-files`, before anything
   packages the crate. Git ignores the folder, and the crate's `include`
   packages it.
   - `crates/cli/build/embedded.rs` is the one list, which `build.rs`, the
     copier and the test of the MCP server's inputs all include.
   - `build.rs` reads the originals whenever it is in a checkout, so a
     copy left there is never built from. In a package it reads the
     copies, and says how they are made when there are none.
   - `package-files` refuses to write a `Cargo.toml`.
   - The package leaves out the crate's tests, which read the repository.
3. **Every package is compiled before a token exists, and none beside it.**
   CI's `checks` job and `release.yml`'s `package` job compile all of them,
   with no `--no-verify`. `publish` uploads with `--no-verify`, from the
   same commit and lockfile, with the copies `package` made (an artifact)
   and the crate list `plan` made. It runs no other `cargo` command, and
   the token step is the last before the upload.
   - Both packaging jobs and `publish` run `git diff --exit-code HEAD`
     first, since `--allow-dirty` drops cargo's own check.
   - CI compiles in a folder outside the checkout, then runs the `shuyi`
     it built there (`scripts/check-packaged-shuyi.sh`).
   - `crates/xtask/src/workflows/packages.rs` tests both workflows.
4. **`check-publish` fails an engine crate that lacks** `description`,
   `keywords`, `categories`, `readme` or `documentation`, a README file, or
   its own `LICENSE-MIT` and `LICENSE-APACHE` equal to the root's. The
   license files are committed copies.

## Consequences

- A file read from outside a crate fails CI on the pull request that adds
  the read, whichever crate it is.
- A new folder or file that `shuyi` embeds is one line in `embedded.rs`.
- `cargo package -p shuyi-cli` by hand needs `cargo xtask package-files`
  and `--allow-dirty`. The package's `.cargo_vcs_info.json` says `dirty`,
  and its commit is right.
- CI's `checks` job takes longer; ticket 4247's notes give the minutes.
- A change to a license file is made in nineteen places, which
  `check-publish` lists.
- `shuyi-app` embeds all seven profiles, not its three: about 4 KB more in
  a game.

## Alternatives considered

- **Committed copies in the crate, checked against the root's.** That is
  2.7 MB twice in the repository, and every change to a skill, a page or an
  example would carry its copy.
- **Moving `templates/` into `crates/cli`.** It would take one folder out
  of the copies, and the step is needed for the others anyway. Everything
  that reads the template by path would move for it.
- **Symbolic links.** Git on Windows checks them out as text files unless
  the machine is set up for them.
- **Keeping `cargo publish`'s own build in the `publish` job.** Every
  dependency's build script and proc macro would run beside the token.
