# A new game from each template (CI's `templates` job)

`shuyi new` makes a game from each template, and the made game runs its
own gates. `cargo xtask gates` runs both when the diff touches what a
game is built from ([*The code gates*](code.md)). From the repository root, for `grid` (made with
`--no-examples`, as CI makes it) and then `blank`:

```bash
cargo run -q -p shuyi-cli --locked -- new ../demo-grid --template grid --engine-path "$PWD" --no-examples
cd ../demo-grid
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo shuyi check
cargo shuyi check --target all
cargo shuyi check-keys
cargo shuyi check-skills .claude/skills
cargo shuyi lint
```

`templates/` is not in the workspace, so `cargo fmt --all` here never
formats its files; the made game's `cargo fmt --all --check` is what
catches them (rustfmt's import order has failed CI this way).

Two more steps of the job run only in CI: that the rules crate's fence
holds, and that `shuyi lint` finds what breaks the game's code (both on the
`grid` game, with code written to break them).
