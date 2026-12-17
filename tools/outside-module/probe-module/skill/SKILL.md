---
name: shuyi-probe
description: The probe module of Shuyi Engine's repository — a module written from outside the engine's workspace that CI builds against each engine commit, to try the extension API (a hook, state on the context, a debug entry, a format with import settings). Use when changing what an outside module can reach, when the probe's CI step fails, or as a small worked example of an outside module. Not a module any game installs.
license: MIT OR Apache-2.0
metadata:
  version: "1.0"
---

# The probe module

`shuyi-probe` is a module as an outside author writes one: a crate of its
own workspace that names the engine by its git URL, installs through
`Module`, and adds a file format. It is never published, and no game
uses it. CI's `modules` job builds and tests it against each commit, so a
change to the engine that an outside module would trip on fails there.

## What it uses

- `impl<G: GameData> Module<G> for Probe`: a module for any game.
- `Install::hook` with `Hook::BeforeUpdate` and `Hook::DrawOver`.
- `Install::state` with a `ProbeState`, which a screen reads with
  `ctx.module_state::<ProbeState>()`, and the hook changes with
  `ctx.module_state_mut`.
- `Install::debug_entry` with a closure over the probe's label
  (`debug_label`, made from its file's greeting), which a generic
  `fn count_again<G>(label)` makes the entry from: an entry carries what
  its module was made with.
- `ProbeDef` (`AssetKind`), read from a `.probe` file by `ProbeText`
  (`TextFormat`), with the import settings `Shout` (section `shout`):
  `shuyi_probe::formats` registers both on a game's `Formats`.

## When it fails in CI

The step runs from the repository's root:

```bash
cp Cargo.lock tools/outside-module/Cargo.lock
U='patch."https://github.com/ibasho-corp/shuyi-engine"'
cargo test --manifest-path tools/outside-module/Cargo.toml \
  --config "$U.shuyi.path=\"crates/shuyi\"" \
  --config "$U.shuyi-cli.path=\"crates/cli\"" \
  --config "$U.shuyi-platform.path=\"crates/platform\""
```

A failure is a change to the extension API an outside module sees. Fix
the probe the way an outside author would have to, and write what they
change in the ticket's `Breaking:` line, or put the API back.
