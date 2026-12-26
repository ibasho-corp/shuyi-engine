# The ECS research harness (ticket 2904)

One workload run over several stores, so the stores are measured against
the engine's rules the same way: determinism, the world as text, `no_std`,
size and speed. The results and the decision are in
[`docs/research/ecs.md`](../../docs/research/ecs.md) and the ADR that
amends ADR-0003 §4.

It is a crate **outside the engine's workspace**: the root `Cargo.toml`
lists it under `exclude`, and its own empty `[workspace]` gives it its own
`Cargo.lock`, so no candidate enters the engine's lock.

**Lifetime.** Ticket 2705 (units at scale) reuses it. 2705's last commit
deletes this folder, its `exclude` line in the root `Cargo.toml`, and its
step in CI's `determinism` job.

## What is here

- `src/scenario.rs`: the workload, plain values and pure functions that
  name no store: units with a position, a velocity, an id, hits and an
  optional `Heavy` marker; each step churns (despawns, toggles the marker,
  respawns) every ten ticks, moves, collides on a grid and counts.
- `src/lib.rs`: the `Candidate` trait every store implements, the
  canonical dump and its hash (`shuyi_core::state_hash`), and
  `each_candidate`, the one list of candidates.
- One module per candidate, each behind its own feature: `arena` (the
  baseline and the reference, a stand-in for 2139's `Arena<T>`), `hecs`,
  `bevy` (`bevy_ecs` alone, `bevy_reflect` off; `parallel` adds its
  multi-threaded executor) and `own` (an ECS of our own).
- `tests/determinism.rs`: two runs agree, every candidate agrees with the
  arena, the world goes to text and back (the arena and our own keeping
  their ids and order), and the hashes equal `golden/hashes.ron`,
  natively and on wasm32.
- `src/bin/bench.rs`: the time of one step at 1 000 and 10 000 units.

## Commands

From the repository's root (Git Bash):

```sh
# The tests, every candidate:
cargo test --locked --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own,parallel
# Rewrite golden/hashes.ron (keeps the entries of candidates not built):
ECS_GOLDEN_WRITE=1 cargo test --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own,parallel --test determinism
# The tests on wasm32 under wasmtime, as CI's determinism job runs them:
W=$(pwd -W)  # $PWD on Linux
CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime run --dir=$W::$W" \
  cargo test --target wasm32-wasip1 --locked --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own -- --nocapture
# The no_std probe (rule 3), one candidate at a time:
cargo build --locked --manifest-path research/ecs/Cargo.toml --lib --no-default-features --features hecs --target thumbv7em-none-eabihf
# The bench, in release:
cargo run --release --locked --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own,parallel --bin bench -- --json bench.json
```

`cargo fmt --manifest-path research/ecs/Cargo.toml` formats it: the
workspace's `cargo fmt --all` doesn't reach it.

It builds `shuyi-core` and `shuyi-assets` by path, so CI runs it
without `--locked`: a PR that changes their dependencies doesn't fail
on this folder's lock, and the candidates' versions stay the lock's.
`cargo update --workspace --manifest-path research/ecs/Cargo.toml`
refreshes the lock by hand.
