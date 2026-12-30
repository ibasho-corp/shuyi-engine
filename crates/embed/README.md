# shuyi-embed

Embeds a folder of files in a program: a build script walks the folder and writes a sorted table
of paths and `include_bytes!`, on any target, with or without `std`. A cut list makes a smaller
edition (a demo) of the same folder: files left out, and data files trimmed to the entries it uses.

It is one of the crates of [Shuyi Engine](https://github.com/ibasho-corp/shuyi-engine), a 2D game
engine in Rust. A game names [`shuyi`](https://crates.io/crates/shuyi), which brings it in, and not
this crate.

Its documentation is on [docs.rs](https://docs.rs/shuyi-embed).
