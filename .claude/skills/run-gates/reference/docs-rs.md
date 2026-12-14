# The docs as docs.rs builds them (CI's `checks` job, CI only)

Not a local gate: it needs the api check's nightly (`NIGHTLY` in
`crates/xtask/src/api.rs`). docs.rs builds each crate as the root of its
own build, offline, on a nightly, with the features of its manifest's
`[package.metadata.docs.rs]`, which are its `API_CRATES` entry's, and
`--cfg docsrs`, which with `#![cfg_attr(docsrs, feature(doc_cfg))]` in its
root labels each item with the features it needs. The `docs` gate builds
only the default features, so a broken intra-doc link behind a feature
shows here alone (ticket 2872). To reproduce a failure, from the
repository root:

```bash
rustup toolchain install nightly-2026-08-16 --profile minimal   # once
cargo xtask docs-rs shuyi-ui   # one crate; without a name, every crate of API_CRATES
```

It copies the workspace's files to `target/docs-rs/tree`, drops the
root's `[patch.crates-io]`, makes each crate's copy the root of a
workspace of its own with the repository's `Cargo.lock` beside it, then
runs `cargo fetch` and `cargo +<nightly> rustdoc --lib --offline --locked`
with `RUSTDOCFLAGS="--cfg docsrs -D warnings"` and no `RUSTFLAGS`, all in
`target/docs-rs/target`. A failure names the crate and rustdoc's first
error. After `shuyi-platform` it checks that `Harness`'s page carries the
`harness` feature's label. A feature of `LEFT_OUT` in
`crates/xtask/src/docs_rs.rs` is emptied in its crate's copy, with the
optional dependencies only it names, for the reason written there.

On Windows it documents for the host, not docs.rs's
`x86_64-unknown-linux-gnu`: the links are the same, and CI's runner is
that target. The website's `/api/` is built with the same lists, on
stable and so without the labels: `cargo xtask docs-rs --features-flag`
prints them as one `--features` value (`pages.yml`).
