`Apiary` is the whole state, and the save holds it as serde writes it:
once players have saves, a change to its fields raises `Save::VERSION` in
`crates/game/src/stages/idle_panels.rs`, and `SaveFormat::upgrade` there
reads the saves of the versions before. Every count that grows is a
`BigNum`. Time is a command too, `Command::Advance(steps)`, 60 steps a
second, and the state moves once each whole second of them: an hour in
one advance and in many must end the same (a test holds it to that),
since the time away is played in slices.

The prices and what each source makes are the tables at the top of
`src/lib.rs`. After changing one, `cargo shuyi playtest` says how many
seconds a bot takes to each milestone, and `crates/game/playtest.ron`
holds the longest the game allows, which the tests check too.

The panels that play these rules are
`crates/game/src/stages/idle_panels.rs` and its folder, and its tools are
`idle_panels/tools.rs`:

| Command | What it tells you |
| ------- | ----------------- |
| `cargo shuyi check` | the files' errors |
| `cargo shuyi run --script "Enter Enter Down Enter" --frames 120` | the screens, the state, and the sounds, two seconds after the first bee |
| `cargo shuyi scene --script "Enter" --path /honey` | one value of the state, by JSON Pointer; `--shape` gives every key it may hold |
| `cargo shuyi playtest` | the seconds to each milestone, and whether `playtest.ron` holds |
| `cargo shuyi frame-png panels.png --keys "Enter Enter"` | a picture of a frame, with no window |
