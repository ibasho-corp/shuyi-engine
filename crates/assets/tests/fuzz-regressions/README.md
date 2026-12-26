# Kept fuzz inputs

Inputs the fuzz job (`.github/workflows/fuzz.yml`, ticket 2020, ADR-0172)
once crashed with, kept after the fix so the crash can't come back. Each
folder is a target of the fuzz crate (`fuzz/`):

- `formats/`: every format of the fuzz registry reads it
  (`shuyi_assets::fuzz::formats`);
- `pack/`: it is opened as a pack, then read as a plan for one
  (`shuyi_assets::fuzz::pack`).

`cargo test -p shuyi-assets --test it fuzz` replays every file of both
folders on stable, everywhere `cargo test --workspace` runs; the fuzz job
also starts from them. The script sandbox keeps its own in
`crates/script/tests/fuzz-regressions/`.

A file is the input as the job uploaded it, minimized with `cargo fuzz
tmin` when that works. Name it in lowercase words joined by `-`, after the
bug ticket that fixed it (`2391-deep-ron-nesting`), with no extension.
`empty` and `header-only` are the two inputs the folders started with.
