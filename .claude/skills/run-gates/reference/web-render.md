# The web build in a browser (CI's `web-render` and `web-tutorial` jobs, CI only)

The `web-render` job (ticket 2019) opens every example's web build, Hello,
Grid's capture build and the render card in headless Chromium with
`tools/web-check/check.py`, and fails on a console error, a page error, a
failed request or a canvas of one colour. It needs Python 3 and
Playwright, so it isn't one of these gates. Its wasm32 clippy step is in
the `wasm` job:

```bash
cargo clippy --target wasm32-unknown-unknown -p shuyi-app --features capture,link --lib --examples --locked -- -D warnings
```

The `web-tutorial` job (ticket 3502) boots each step of the book's
project the same way, from its copy with its exercises' checks
(`cargo xtask exercises --copy`), in two legs of every other step. Each
leg builds its steps in one folder, `target/web-tutorial/box-pusher`, so
the dependencies build once a leg: a release web build's flags name its
folder. A failed step is named in an `::error::` line and in the leg's
`failed steps:` line.

Running `check.py` by hand: `crates/cli/web/README.md`, *Checked in CI*.
