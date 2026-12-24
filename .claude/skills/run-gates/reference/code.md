# The code gates (CI's `ci.yml`)

A change that can move what the tutorial's game draws also runs `cargo xtask
tutorial-tries --check` (CI's `tutorial-tries` job, ticket 2818). It takes
minutes, as it builds a copy of a step for each picture; name a try to check
only it. `cargo xtask gates` runs it when the diff touches what a game is
built from (below), the tutorial's steps (`site/tutorial/`), its pictures
(`site/static/tutorial-tries/`), the book's pages or its game
(`site/snippets/`), or the runner (`crates/xtask/src/tries.rs`). After a change on purpose, `cargo xtask tutorial-tries` remakes them:
look at each picture before you keep it.

A change to a step, to the book's exercises or to `site/exercises/` also runs
`cargo xtask exercises` (CI's `exercises` job, ticket 2828): it copies each
step with its exercises' checks compiled in, and runs fmt, Clippy and the
checks' tests in each copy. Name a step to check only it. `cargo xtask
gates` runs it when the diff touches what a game is built from, the
steps, `site/exercises/`, the box-pusher pages, or the runner and what it
calls (xtask's `exercises`, `book`, `llms` and `tries`).

**What a game is built from** (`builds_a_game` in `gates.rs`): the
crates' code under `crates/` (not xtask's, and not a test's: a `tests/`
or `benches/` folder, a `tests.rs`, a `.snap`), `templates/`, `skills/`,
`.cargo/`, `docs/modules.ron`, `LICENSE-MIT`,
`LICENSE-APACHE`, and the root's `Cargo.toml`, `Cargo.lock` and
`rust-toolchain.toml`. A diff touching none of those, such as a crate's
test or `tools/compile-budget.ron`, builds no game locally.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --features shuyi-app/capture,hello-grid/capture --locked -- -D warnings   # pedantic: the workspace's lints
cargo test --workspace --locked --no-fail-fast   # without --no-fail-fast cargo stops at the first failing test binary
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
cargo xtask check-doc-examples   # each entry point of tools/doc-entry-points.ron has a Rust code fence in its own doc comment (ticket 2842)
cargo deny --all-features check   # as CI's action: the features off by default too
cargo deny --all-features --manifest-path tools/crew/Cargo.toml --config deny.toml check   # Shuyi Crew's pin, a lock of its own (ADR-0255; CI's `crew` job)
cargo machete
```

**The `msrv` job** (CI only, ticket 3511,
[ADR-0238](../../../../docs/adr/0238-the-published-minimum-rust-trails-the-pin.md))
checks the workspace, less `xtask`, on the root `Cargo.toml`'s
`rust-version`, the oldest Rust a game may build the engine with, which
it reads at run time. To run it here, with `1.98` read from that line:

```bash
rustup toolchain install 1.98 --profile minimal
cargo +1.98 check --workspace --exclude xtask --locked --features shuyi-app/capture,hello-grid/capture
```

It fails on a language feature newer than that Rust; a std API newer
than it already fails clippy on the pin (`incompatible_msrv`). Write the
older form, or raise `rust-version` as the ADR's point 4 says.

CI's `test` job runs the tests on nextest (`cargo nextest run --workspace
--exclude xtask --locked --no-fail-fast --profile ci`), each test in its
own process, then the doctests with `cargo test --workspace --exclude
xtask --locked --doc --no-fail-fast` (ADR-0206). xtask's tests read the
repository's docs and tickets, so `xtask-tests` runs them on every push,
docs-only ones included, and a docs push never reuses their result
(ADR-0243). On Windows the tests run in two legs, `test
(windows-latest, 1/2)` and `(2/2)`, each with `--partition hash:M/2`,
and the doctests in the first (ADR-0225); `cargo nextest list
--partition hash:M/2` says which leg runs a test. Locally `cargo test`
stays the command: it
runs the same tests, and a person needs no nextest. A test that fails
only in CI may rely on sharing a process with other tests (a global, the
working directory, a fixed temporary path): reproduce it as CI runs it,
with `cargo install --locked cargo-nextest` once, then:

```bash
cargo nextest run -p <crate> --profile ci
```

The check that the workspace's games reuse its test build
(`crates/cli/tests/it/builds.rs`) runs in CI's test job alone, where that
build exists; elsewhere it prints `skipped` and passes (ticket 3978). To
run it locally: `SHUYI_WORKSPACE_TESTS=1 cargo nextest run --workspace`.

The test of a game on a registry's engine (`crates/cli/tests/it/registry.rs`)
runs in CI's `checks` job alone, which has the engine's packages; elsewhere
it prints `skipped`, with the commands that run it.

`cargo test` also checks the skill pack (`crates/cli/tests/it/skills.rs`).
To see its problems alone:

```bash
cargo shuyi check-skills skills --tickets tickets/open
```

The web build of the examples, from each example's folder (CI's `wasm`
job; the page goes to its `dist/web/`):

```bash
for dir in examples/*/; do (cd "$dir" && cargo shuyi web --release); done
```

Each example that lists `targets` in its `shuyi.ron` fits them (ADR-0008
§1; CI's `wasm` job), from its folder:

```bash
for dir in examples/*/; do (cd "$dir" && cargo shuyi check --target all); done
```

The script runtime builds for the web (CI's `wasm` job, ticket 2101):

```bash
cargo clippy --target wasm32-unknown-unknown -p shuyi-script --lib --locked -- -D warnings
```

The crates' layers (CI's `checks` job, ADR-0032): which engine crate
depends on which, the outside crates of the pure ones, no device crate
below any crate but the backend's, and the float ban in the simulations,
as `tools/layers.ron` writes them. A new engine crate, engine edge or
outside crate of a pure crate adds its line there in the same PR.

```bash
cargo xtask check-layers
```

No two workspace packages build a binary, or an example, of the same
name (CI's `checks` job, ticket 2056): Cargo writes them to one file, and
on Windows the MSVC linker fails when both link at once.

```bash
cargo xtask check-targets
```

A crate that copies the workspace's lints instead of inheriting them
(`[lints]` without `workspace = true`, because Cargo can't override one
inherited lint) holds every `[workspace.lints]` entry at its level
(CI's `checks` job and `--fast`, ticket 3261). Only the entries the
allowlist in `crates/xtask/src/lint_copy.rs` names for that crate differ:
`unsafe_code` in the backends and `shuyi-alloc-count`. A new lint in the
workspace is added to each copy.

```bash
cargo xtask lint-copy
```

The publish list (CI's `checks` job, ADR-0152): every engine crate is
published at the workspace's version, every other member says
`publish = false`, and an engine crate's dependencies on the others come
from `[workspace.dependencies]`, pinned with `=` (dev-dependencies stay
path-only). CI also checks each name is held on crates.io (`--index`,
which needs the network) and packages the fourteen together
(`cargo package --no-verify`; see ADR-0152 §3).

```bash
cargo xtask check-publish
```

The modules (CI's `modules` job, ADR-0009): no default crate depends on
one; each has a README, its `[package.metadata.shuyi]` and a row in
`docs/modules.md`; its answers are in `docs/modules.ron`; alternatives
name each other; and each feature of the `shuyi` crate names a row, but
the default engine's own (`std`, `app`, …) and its kits (`grid`,
`dialogue`, `cinematic`, `bots`: ADR-0173). Then the default crates
without their kits, and `shuyi-ui` with each kit off in turn; the `shuyi`
crate as the default engine, with each module's feature alone (`cargo
build -p shuyi --features <feature>`, for each), and with every one:

```bash
cargo xtask check-modules
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,dialogue,cinematic --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,grid,cinematic --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-ui --no-default-features --features std,grid,dialogue --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-core --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi-platform --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi --no-default-features --features std --locked
CARGO_BUILD_WARNINGS=deny cargo check -p shuyi --no-default-features --features std,app --locked
cargo build -p shuyi --locked
cargo test -p shuyi --all-features --locked
```

The crates a Playdate game builds without `std` (CI's `no-std` job,
ADR-0008 §5). Add the target once:

```bash
rustup target add thumbv7em-none-eabihf
```

It builds on Windows with the GNU host toolchain. A library build for
the target needs no linker for the target: only the build scripts and
proc macros are linked, for the host, by MSYS2's `gcc` as usual.

```bash
cargo build -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-alloc-count -p shuyi-procgen -p shuyi-ecs --no-default-features --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-core --no-default-features --features bots --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-ui --no-default-features --features grid,dialogue,cinematic --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-assets --no-default-features --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-assets --no-default-features --features sfx --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-assets --no-default-features --features json --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-ui --no-default-features --features raster --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-platform --no-default-features --features capture,grid,dialogue,bots --target thumbv7em-none-eabihf --locked
RUSTFLAGS="--cfg shuyi_playdate_sdk" cargo build -p shuyi-playdate --target thumbv7em-none-eabihf --locked
cargo build -p hello-grid --lib --no-default-features --features playdate --target thumbv7em-none-eabihf --locked
cargo xtask check-no-std   # no `std::` path outside cfg(feature = "std") in those three
CARGO_BUILD_WARNINGS=deny cargo test -p shuyi-core -p shuyi-ui -p shuyi-platform -p shuyi-sound -p shuyi-procgen -p shuyi-ecs --no-default-features --locked --no-fail-fast
```

The first builds them without the default engine's kits, the next two
with them (ADR-0173). The last runs their tests without `std` on the
host, the headless backend's included, every kit's too (each crate's
dev-dependency on itself names them), and fails on a warning in them. It denies warnings
with cargo's `build.warnings` setting, not `RUSTFLAGS`: the flags are
part of every unit's hash, so a `RUSTFLAGS` of its own built each
dependency again (ticket 2079).

Code that needs `std` goes behind `cfg(feature = "std")`: on the line
with its `std::` path, or in a module whose file starts with
`#![cfg(feature = "std")]`. A test that needs `std` (an asset converter,
`catch_unwind`) gets `#[cfg(feature = "std")]` too.
