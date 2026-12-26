# An outside module

A module and a game written as an outside author writes them (ticket
3518), in a workspace of their own, so the engine's extension API is
tried from outside before the first release freezes it:

- `probe-module/`: the crate `shuyi-probe`, a `Module` of any game, with
  a hook, state on the context, a debug entry, and a file format with
  import settings ([its README](probe-module/README.md), [its
  skill](probe-module/skill/SKILL.md));
- `probe-game/`: a small game that reads a file of the module's format,
  installs the module, and is driven by the Harness in its test. No
  window.

Both name the engine by its git URL. Nothing here names a path into the
repository's crates: the command below, and CI's `modules` job, point
that URL at the checkout. The third-party crates are the versions the
workspace locks: the root's `Cargo.lock` is copied in first (this folder
ignores its own).

## Run it

From the repository's root, in PowerShell:

```powershell
Copy-Item Cargo.lock tools/outside-module/Cargo.lock
$u = "patch.'https://github.com/ibasho-corp/shuyi-engine'"
cargo test --manifest-path tools/outside-module/Cargo.toml --target-dir target --config "$u.shuyi.path='crates/shuyi'" --config "$u.shuyi-cli.path='crates/cli'" --config "$u.shuyi-platform.path='crates/platform'"
```

`cargo clippy --all-targets -- -D warnings` takes the same arguments.
`cargo fmt` takes no `--config`, and needs no engine to format:

```powershell
cargo fmt --manifest-path tools/outside-module/Cargo.toml --all --check
```

CI runs all three.
`--target-dir target` shares the workspace's build of the engine.

## What it found

The friction an outside crate met, and the ticket or fix of each, is in
ticket 3518's completion notes. How the extension traits are versioned
is ADR-0192.
