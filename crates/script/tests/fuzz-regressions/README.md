# Kept fuzz inputs of the script sandbox

Scripts the fuzz job's `script` target (`.github/workflows/fuzz.yml`,
ticket 3552, ADR-0172) once crashed the sandbox with, kept after the fix so
the crash can't come back. Each is compiled, run and its `main` called
through `shuyi_script::fuzz::script`, twice.

`cargo test -p shuyi-script --test fuzz` replays every file here on stable,
everywhere `cargo test --workspace` runs; the fuzz job also starts from
them.

A file is the input as the job uploaded it, minimized with `cargo fuzz
tmin` when that works. Name it in lowercase words joined by `-`, after the
bug ticket that fixed it (`2391-a-panic-in-a-map-index`), with no
extension. `deep-expression`, an expression that nests deeper than
`Limits::expression_depth`, is the input the folder started with.
