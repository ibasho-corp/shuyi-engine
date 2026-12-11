# ADR-0203: The in-house sound is the default by either door, quad-snd stays a plain dependency, and every game patches its ALSA bindings

- **Status:** Accepted
- **Date:** 2026-12-05
- **Related tickets:** 3084 (this), 3079, 3031, 3032, 2084
- **Amends:** ADR-0068 §8 (quad-snd stays a plain dependency until 3079);
  ADR-0142 (every game carries the patch, not only one that turns
  `in-house-sound` on)
- **Governs:** `crates/app/Cargo.toml`, `crates/shuyi/Cargo.toml`,
  `templates/shuyi-default/base/Cargo.toml.tmpl`,
  `crates/cli/src/contract/new.rs`, `crates/xtask/src/tries.rs`,
  `crates/xtask/src/compile_messages.rs`, `crates/xtask/src/docs_rs.rs`

## Context

ADR-0068 §5 has 3084 make `shuyi-app`'s `in-house-sound` the default, with
quad-snd still selectable and no feature named for it (§8): going back is
`default-features = false`, and §8 says quad-snd becomes "an optional dependency
named with `dep:`". Three facts of the code meet that plan:

- **An optional dependency is only ever turned on by a feature.** If quad-snd were
  optional, `default-features = false` would leave the build with no backend's
  crate, and only a feature that names it could bring it back: the feature §8
  forbids.
- **quad-snd is in every build anyway.** The workspace's macroquad keeps `audio`
  until 3079 (ADR-0068 §7), and macroquad's `audio` depends on quad-snd. So an
  optional quad-snd in `shuyi-app` takes nothing out of a build, and in particular
  never leaves a default build with one crate saying `links = "alsa"`.
- **A game reaches `shuyi-app` by two doors.** Through `shuyi`, whose dependency on
  it has default features off (the workspace's entries all do, ADR-0152), and
  directly, where `shuyi new` names it for its `link` feature with its default
  features on. `shuyi-app`'s default alone reaches only the second, and only while
  the game's `link` is on.
- **A game picks its kits by turning `shuyi`'s default features off** and naming
  the ones it keeps (the book's *Games and screens*, ADR-0173), as the engine's
  own example games do. Such a game names no `shuyi-app`, so it needs a name on
  `shuyi` to keep the default sound.

And with both quad-snd and CPAL in the graph, Cargo refuses a build that doesn't
patch `quad-alsa-sys` at its root (ADR-0142), on every system.

## Decision

1. **The in-house sound is `shuyi-app`'s default and `shuyi`'s.** `shuyi-app`'s
   `default` gains `in-house-sound`. `shuyi` gains a feature of the same name,
   `in-house-sound = ["app", "shuyi-app?/in-house-sound"]`, on by default, so a
   game that picks its kits names it with them. Its name is kept for good, as
   `shuyi-app`'s is (ADR-0068 §8): once quad-snd is gone, or the replacement
   given up, it does nothing, and the API check holds it. `check-modules` knows it
   as the default engine's, no module. The engine's example games name it in their
   `window` feature, and the book's example of a game that picks its kits does.
2. **Going back is turning the default features off.** On `shuyi`, naming the rest
   of its default (`std`, `app`, `system-languages`, `grid`, `dialogue`,
   `cinematic`, `bots`) without `in-house-sound`; on a direct `shuyi-app`, with
   `default-features = false`. No feature is named for quad-snd.
3. **quad-snd stays a plain dependency of `shuyi-app` until 3079.** The backend is
   chosen in code by `cfg(feature = "in-house-sound")` as before. This amends
   ADR-0068 §8's "optional dependency" and keeps its intent: no feature is named
   for quad-snd. `cargo test -p xtask`'s fence still fails a `shuyi-app` that makes
   it optional or loses it.
4. **A build with the default off stays off it.** `shuyi-app`'s dev-dependency on
   itself turns the default features off, or an example built with
   `--no-default-features` (the quad-snd probe) would get the in-house sound back
   through it. CI's `sound-parity` job holds it: `cargo tree` of such a build must
   not reach `shuyi-sound-out`, and its tests run there.
5. **Every game patches `quad-alsa-sys` with the engine's.** `shuyi new` writes
   `[patch.crates-io] quad-alsa-sys` into a new game's root `Cargo.toml`, from the
   engine's own source: its folder `tools/sound-parity/quad-alsa-sys-held` in a
   checkout, the same git commit or branch as the engine's crates otherwise (Cargo
   finds a package of a git source by its name). A game made before must add the
   line to move its pin past 3084 (its handoff says so). 3079 takes the patch out
   of the template with quad-snd; giving up takes it out too (the footprint).

## Consequences

- A game that moves its pin plays through the in-house mixer and CPAL with no
  change to its code, and one line in its root `Cargo.toml`.
- A stripped release game is about 450 KB bigger on the default (Snake on
  Windows GNU: 5,188,096 bytes on quad-snd, 5,647,360 on the in-house sound), and
  a new game's crates go from 189 to 229 (`tools/compile-budget.ron`).
- Going back costs a game its default list written out, not a feature name that
  could go away (2084). A game that picks its kits and leaves `in-house-sound` out
  plays on quad-snd until 3079: the book's example names it, so a game copying it
  keeps the default.
- A macOS game on the default may not start before macOS 14.2, CPAL's floor
  (ADR-0142); Nick's cutoff (decision of 2026-11-29) is the M1 and 14.2, and 3359
  writes it in the package.
- `shuyi-app` and `shuyi` with their default features don't build outside a root
  that holds the patch: docs.rs and a crates.io consumer among them. The API check
  and its docs.rs imitation already build without `in-house-sound` (ADR-0075),
  and 3079 removes the need before the first release can ship quad-snd.

## Alternatives considered

- **quad-snd optional, as ADR-0068 §8 wrote:** nothing would bring it back with the
  default off but a feature named for it.
- **`shuyi`'s default naming `"shuyi-app?/in-house-sound"`, with no feature of
  its own:** no second name to keep, but a game that picks its kits (it names no
  `shuyi-app`) could then never have the default sound.
- **Turning it on in `shuyi`'s `app`:** a game could never turn it off again.
- **Making macroquad's `audio` optional, so a default build has one `links`:** that
  feature would be named for quad-snd, and removing `audio` is 3079's.
