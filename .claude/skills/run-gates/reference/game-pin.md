# The game at the next pin

An API change here breaks the game when it moves its pin
(`shuyi-engine.rev` in the game repository). The ticket's `Breaking:`
lines tell the game's pin bump what changed and what to do. Before
pushing one, build the game against this working copy: in the game's
checkout, `cargo xtask engine` puts this repository in its
`shuyi-engine/` folder, and `cargo test --workspace` there builds the
game on it.
