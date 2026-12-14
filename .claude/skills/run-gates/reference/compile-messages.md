# What the compiler tells a game (CI's `checks` job)

The traits a game implements carry `#[diagnostic::on_unimplemented]`, so
a missing impl says what to write and where to read (ticket 2510). Each
fixture in `crates/xtask/compile-messages/` misses one impl, and its
`//~ <text>` lines at the top are text its errors must hold. The command
checks them all as one package in `target/compile-messages/`, and fails
a fixture that compiles or whose errors lack a text:

```bash
cargo xtask compile-messages   # one `cargo check` of the engine and the 18 fixtures
```

A changed attribute's text changes its fixture's `//~` lines in the same
PR. A new trait a game implements gets the attribute and a fixture.
