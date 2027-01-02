# Golden tables (CI's `determinism` job)

Golden tables (`shuyi_assets::golden`, ticket 2116) pin values a build
gives: a decoded asset's `state_hash` (`crates/assets/tests/golden/formats.ron`),
a record's state hash at each step (`examples/hello-grid/tests/golden/hello-grid.ron`),
a script's rendered samples (`crates/sound/tests/golden/mix.ron`).
Their tests have `golden` in their names. They run:

- natively in the `test` job, on x64 (Windows, Linux) and ARM64 (macOS);
- on wasm32 under wasmtime in the `determinism` job, with every unit and
  integration test of `shuyi-core`, `shuyi-assets`, `shuyi-ui`,
  `shuyi-platform` and `shuyi-sound`, and Hello, Grid's, Snake's
  and Embers' `golden` tests.

A table's test that fails prints the rows that moved and the new table.
Bless it, which runs the golden tests, writes each table they print and
runs them again:

```bash
cargo xtask golden --bless
```

New rows are not a break. A changed or removed row is: add a `Breaking:`
line naming the table (`Breaking: shuyi-assets: formats.ron "lights:
lights": <what a game sees>`) to the ticket's completion notes. If you
didn't mean to move it, find what did.

The wasm32 run is not a local gate. It needs the target and wasmtime at
the version CI pins:

```bash
rustup target add wasm32-wasip1
cargo install --locked wasmtime-cli@49.0.3
```

To reproduce a failure of the job (ticket 3946: not before the push),
run it with the job's runner and these commands (in Git Bash, from the
repository root):

```bash
export CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime run --dir=$PWD::$PWD --env=CI=true --env=INSTA_UPDATE=no --env=INSTA_WORKSPACE_ROOT=$PWD"
cargo test --target wasm32-wasip1 --locked --no-fail-fast --lib --tests -p shuyi-core -p shuyi-assets -p shuyi-ui -p shuyi-platform -p shuyi-sound -p shuyi-script -p shuyi-net -p shuyi-procgen -p shuyi-ecs -p shuyi-alloc-count -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p hello-grid --no-default-features --test golden -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p snake --no-default-features --test golden -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p embers --no-default-features --test golden -- --nocapture
cargo test --target wasm32-wasip1 --locked --no-fail-fast -p trails --no-default-features --test golden --test room -- --nocapture
cargo test --target wasm32-wasip1 --no-fail-fast --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own -- --nocapture   # the ECS research harness (ticket 2904), outside the workspace: no --locked
```

On Windows only `-- golden` passes in the first: the snapshot tests open
the Windows paths compiled into them, which WASI can't. On Linux (or in
a Linux container) both pass whole. A test that needs threads or
unwinding, which WASI preview 1 lacks, gets `#[cfg_attr(target_os =
"wasi", ignore = "…")]` saying so; any other test that fails on wasm32 is
a determinism bug, never ignored.

A new example with a golden table adds its own step to the job: `cargo
test --target wasm32-wasip1 -p <example> --no-default-features --test
golden`, its window feature off, as Hello, Grid's is.
