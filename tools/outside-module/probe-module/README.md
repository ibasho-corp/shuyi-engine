# shuyi-probe

## What it is for

A module written from outside Shuyi Engine's workspace, to try the
extension API as an outside author meets it (ticket 3518). It counts
frames before each update, draws a greeting over the screens, keeps its
state on the context for screens to read, lists one entry on the debug
menu, and reads `.probe` files with import settings of its own. It serves
the top-down grid, the one direction its game is. CI builds it against
each engine commit.

## What it is not for

No game installs it, and it is never published: it answers no concern of
the catalog. A game that wants a module of its own writes it in its own
crate, as this one is written; `shuyi module new` will make one (ticket
2552).

## What it costs

Nothing in a shipped game: no game builds it. Its WASM size is not
measured, for that reason. Its dependencies are the engine (`shuyi`, with
its default features off; MIT OR Apache-2.0) and `serde` (MIT OR
Apache-2.0). Its tests add `shuyi-cli`.

## Engine versions

| shuyi-probe | Shuyi Engine |
| --- | --- |
| 0.0.0 | the commit it is built with (CI) |

An outside module names the engine versions it builds with in its
`shuyi` dependency's version requirement, and repeats them in this table
(ADR-0192).

## How to start

A game adds its format, reads its file, and installs it:

```rust
use shuyi::assets::Formats;
use shuyi_probe::{Probe, ProbeDef};

let mut formats = Formats::new();
shuyi_probe::formats(&mut formats)?;
let def: ProbeDef = formats.load(&bundle, "greeting.probe")?;
let game = game.with_module(Probe::new(def))?;
```

A screen reads its state:

```rust
if let Some(probe) = ctx.module_state::<shuyi_probe::ProbeState>() {
    buf.print(1, 1, &probe.greeting, ink, paper);
}
```

`probe-game`, beside it, is the whole of it.

## Beside its alternatives

It has none: it answers no concern.
