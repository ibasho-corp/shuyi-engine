# AGENTS.md: the rules

`crates/rules` is the game's rules: pure and deterministic. No I/O, no
clock, no floats, no randomness but the seeded `SimRng` kept in the
state. The state changes only through commands (`TurnRules::apply`). The
same seed and the same commands always give the same game, which
replays, bots and tests rest on.

Clippy (`crates/rules/clippy.toml`) and the layers test
(`crates/rules/tests/layers.rs`) turn these rules into errors, each
saying what to use instead (the `shuyi-gates` skill has the table), and
`cargo shuyi lint` reports them with their file and line. Fix a
failure in the code, never by loosening `clippy.toml` or the test (a
test that must use a float writes
`#[expect(clippy::disallowed_types, reason = "...")]`).
