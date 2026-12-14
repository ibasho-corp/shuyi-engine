# The skill pack's worked examples (CI's `skills` job)

Each skill in `skills/` has a worked example, `example.ron`, that runs on
a game fresh from `shuyi new` (ADR-0043). CI runs them all, in three
shards. `cargo xtask gates` runs them all when the diff touches what a
game is built from ([*The code gates*](code.md)) or their runner
(`crates/xtask/src/skills.rs`, `script.rs`). By hand, run the examples
of the skills a change touches, or of every skill when a change touches
the contract, a problem code or a template:

```bash
cargo xtask skill-examples shuyi-gates shuyi-test   # or no names for every one
```

The games are made in `target/skill-examples/<skill>` (`shuyi new` builds
in this repository's target folder), and build in
`target/skill-examples-build` with no incremental cache.
