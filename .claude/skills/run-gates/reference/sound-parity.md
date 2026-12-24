# The sound gates (CI's `sound-parity` job, CI only)

On a pull request or a push that can change the sound (the header of
`.github/workflows/changes.yml` has the rules; a shared file such as `ci.yml`
or `Cargo.lock` counts only by what changed in it), the `sound-parity` job
records what the backend really emits, natively and in Chromium, and holds it to expected
signals and to its speed budget. It needs PulseAudio on Linux and takes minutes,
so it isn't one of these gates. Its own tests are `cargo test -p xtask
sound_parity`. Running it by hand, and what its cells mean:
[`tools/sound-parity/README.md`](../../../../tools/sound-parity/README.md).

`shuyi-sound` builds without `std`, for its core and mixer, and with its
adapters on the targets they serve:

```bash
cargo test -p shuyi-sound --all-features --locked
cargo xtask sound-parity mixer
cargo build -p shuyi-sound --target thumbv7em-none-eabihf --locked
cargo build -p shuyi-sound --all-features --target wasm32-unknown-unknown --locked
```

**Setting or moving a limit** (#258, #312): find the lean, fix its cause,
never widen a limit; name the runs beside each limit. A cell that fails
now and then is measured, not argued: run the pair N times on one commit
with the calibration workflow ([*When CI fails but local passes*](ci-fails.md),
`-f job=sound-parity`), find where the loss fell in the failing runs'
artifacts (`sound-parity-run-<n>`), and fix that. A limit that still moves
names the calibration run beside it in `tools/sound-parity/budget.ron` and
raises its `version`.
