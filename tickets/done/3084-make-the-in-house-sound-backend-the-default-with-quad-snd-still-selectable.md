---
id: "3084"
title: "Make the in-house sound backend the default, with quad-snd still selectable"
type: infra
milestone: "Engine: in-house platform"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2573", "3032", "2397", "2234", "2275", "2378", "3087", "3365", "3088", "3089", "2044", "2046", "2047", "2049", "2050", "3320", "3351", "3348", "3350", "3360"]
nick_input: none
completed: 2026-12-05
---

# 3084 — The in-house sound backend becomes the default

## Context

Nick asked that the sound replacement stay easily reversible
([decision](../../docs/decisions.md)), so the new default and the removal of
quad-snd are separate steps
([ADR-0068](../../docs/adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md)).
This one is the switch, and undoing it is one line. 3079 waits for the game to
have run on it.

The mixer's buses and effects (3238) start with an ADR on the bus seam,
written before the mixer's public items freeze at the first release. That
seam is additive (`Params` and `Config` are `#[non_exhaustive]`, and a new
`Backend` method has a default body), so this switch does not wait for it.

**From 3351 (done):** a Linux game keeps needing ALSA's library (decision of
2026-12-03), with either backend: neither starts without it, so the switch takes
nothing away, and nothing here changes for it.

## Nick input

None.

## Scope

**In:**
- Run the complete 2573 matrix for every required platform, with the new backend
  against quad-snd on the same corpus. Any mandatory cell not passed stops here.
- Add `in-house-sound` to `shuyi-app`'s default features, and give `shuyi`, whose
  dependency on `shuyi-app` has default features off, a feature of the same name
  in its default; a build on quad-snd turns the default features off. A game on
  the defaults names neither backend. Every migrated consumer follows ([ADR-0203](../../docs/adr/0203-the-in-house-sound-is-the-default-by-either-door-quad-snd-a-plain-dependency-and-every-game-patches-its-alsa-bindings.md)).
- CI keeps recording quad-snd with every cell mandatory, beside the new default.
- Take the default-features half of 2573's fence out of
  `crates/xtask/src/sound_parity/tests.rs`, and keep the half that holds quad-snd.
- **From 3031 and 3032 (done):** a build with `in-house-sound` on needs the root
  `Cargo.toml`'s `[patch.crates-io]` of `quad-alsa-sys`, quad-snd's bindings given
  `alsa-sys`'s under their name and without `links` ([ADR-0142](../../docs/adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md)), which
  Cargo reads only from the root of a build, so a default on would ask it of
  every game while quad-snd is in the graph. macroquad's `audio` keeps quad-snd in
  every build until 3079, so the patch goes in `shuyi new`'s template, and the
  game's handoff names the line its `Cargo.toml` adds (ADR-0203).
- **No feature named for quad-snd** (Nick's no breaking runs after the MVP,
  2026-11-14): a feature added here and removed by 3079 would be a breaking
  release. quad-snd stays a plain dependency, which no feature names (an optional
  one could only come back through a feature), and going back is
  `default-features = false` (ADR-0203, amending ADR-0068 §8).
  **From 2084 (done):** follow the rule it wrote in ADR-0068 §8.
- Hand the game's pin move to the
  game (`engine-change`), naming what to listen for.

**Out (do not do):**
- Removing anything of quad-snd or macroquad's `audio` (3079).
- A runtime switch between backends (ADR-0068).

**Either order with 3238:** if 3238 is done, effects sound in the new
default build; say in `docs/platform-backends.md` that a build on quad-snd
(`default-features = false`) plays the dry mix, and run the matrix on the
dry mix as before; if not, nothing to do (3238 says which backends play
effects when it lands).

## Implementation steps

1. Run the matrix and record its revision.
2. Flip the default, and prove both builds pass in CI.
3. Write the handoff to the game.

## Acceptance criteria

- [x] The complete matrix passes on the new backend, and quad-snd's still does.
- [x] A build selecting quad-snd plays through it, proven by `cargo tree` and a recording.
- [x] Reverting this PR alone returns every game to quad-snd with nothing else to change, but a game made after it that names `shuyi`'s new `in-house-sound` (see *Reverting this PR* below).
- [x] All this PR adds is in `tools/sound-parity/footprint.ron`, and CI's `sound-give-up` job passes: giving up stays one command ([ADR-0068](../../docs/adr/0068-the-sound-replacement-stays-reversible-at-every-stage.md)).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the `sound-parity` job on both backends.

## Completion notes

**What was done:**

- `shuyi-app`'s default features gain `in-house-sound`, and `shuyi` gains a
  feature of that name, on by default, which turns `shuyi-app`'s on: `shuyi`
  depends on `shuyi-app` with default features off, so `shuyi-app`'s default alone
  would have reached a game only through its direct `shuyi-app` line with `link`
  on. A game that picks its kits (the book's *Games and screens*) names it with
  them; the example games do in their `window` feature, and the book's example
  does. Its name is kept for good, as `shuyi-app`'s (ADR-0068 §8): giving up leaves
  `in-house-sound = []`, which the API check and docs.rs then choose, and
  `check-modules` counts it among the default engine's features. Going back:
  `shuyi`'s default features off with the rest named, and `default-features =
  false` on a direct `shuyi-app`.
- `shuyi-app`'s dev-dependency on itself now turns its default features off.
  Without that, every example and test build had the in-house sound whatever the
  command line said, and the quad-snd probe built with `--no-default-features`
  would have recorded the in-house backend twice. CI's `sound-parity` job now
  checks with `cargo tree` that a build without the default features doesn't reach
  `shuyi-sound-out` and one with them does, and runs `shuyi-app`'s tests on
  quad-snd; every quad-snd probe build there says `--no-default-features`.
- `shuyi new` writes `[patch.crates-io] quad-alsa-sys` into a new game's root
  `Cargo.toml`, from the engine's own source (its checkout's folder, or the same
  commit or branch), and a test holds it to the engine's root.
- The fence keeps quad-snd a plain dependency and macroquad's `audio`
  (`quad_snd_stays_selectable`); a new test holds the default by either door.
- `tools/sound-parity/footprint.ron` gains every line this PR adds, so giving up
  puts quad-snd back as the default and takes the patch out of the template.
- The book's project (`site/tutorial/`, ten games of their own) carries the same
  patch: each step's root `Cargo.toml` and lock, recorded with `cargo xtask
  tutorial-steps --record` and `--locks` (patches 02 and 07 changed context
  only). The footprint covers their manifests, locks and those two patches.
- The patch goes at the end of a game's root manifest, after its profiles: the
  skill examples and the book's steps add dependencies just before
  `[workspace.lints.rust]`, by text.
- The book's tries (`cargo xtask tutorial-tries`) copy the root's manifest for a
  step's game; they kept no patch, since only the optional feature needed one
  (3031). They keep the root's patches now, their paths written from the root.
- docs.rs, and `cargo xtask docs-rs`, build `shuyi-app` and `shuyi` without their
  default features (`no-default-features = true`, which the imitation now reads):
  the in-house sound's crates don't build outside this workspace, and the lists
  already name the rest.
- `tools/compile-budget.ron`: a new game's crates go from 189 to 229, the 40 of
  the in-house sound, named there.
- **Size** (rule 13): the in-house sound adds 459,264 bytes to a stripped release
  game, Snake on Windows GNU on 2026-12-05 (5,188,096 bytes on quad-snd, 5,647,360
  on the default). The default is on, as ADR-0068 §5 decided; a game turns it
  off with the default features.
- CI's `sound-give-up` job resolves the book's games again after giving up, and
  checks their locks; the footprint puts back the template's golden hashes and
  the budget.
- ADR-0203, whose `Amends:` line names ADR-0068 §8 and ADR-0142; the adr-index bot
  writes their changed-by links on `main` after the merge (ADR-0205).

**Evidence:** CI run 47507048999 on 743c9716 (this branch, `main` at ab1285d3
merged in its base): every `sound-parity` job passed, the in-house backend's
cells and quad-snd's with every cell mandatory, on Linux, Windows, macOS
(Apple silicon) and the web, with `sound-linux-floor` and both `sound-macos`
runners; its first step proved with `cargo tree` that a build without the
default features reaches no `shuyi-sound-out` and ran `shuyi-app`'s tests on
quad-snd, whose probe (`--no-default-features`) made the quad-snd recordings.
`sound-give-up` passed: giving up, the book's games resolving again, and what is
left building and passing its checks. Every other job passed but `coverage`, on
the corrupt `.profraw` merge 3910 is open for (every test in it passed), and
`tickets`, on the ticket still open. Locally: `cargo xtask gates --fast`, and
clippy and the tests of `shuyi-app` (both backends), `shuyi-cli`, `xtask`,
`shuyi` and the three example games.

**Reverting this PR:** every game made before it, and every game on the
defaults, goes back to quad-snd with nothing to change; a game's
`quad-alsa-sys` patch line stays harmless. A game made after it that picks its
kits and names `shuyi`'s new `in-house-sound` would have to drop that name:
giving up (ADR-0068's route back, not a revert) keeps it, doing nothing.

**Deviations:**

- The ticket was 34 days old. Its "make quad-snd an optional dependency named with
  `dep:`" can't hold: an optional dependency comes back only through a feature,
  which ADR-0068 §8 forbids, and macroquad's `audio` keeps quad-snd in every build
  anyway. quad-snd stays a plain dependency (ADR-0203 amends §8), and the ticket's
  scope says so.
- "Add `in-house-sound` to `shuyi-app`'s default features" alone would not have
  reached a game through `shuyi`: `shuyi`'s default names it too.
- "The game's `Cargo.toml` in this PR": the game's manifest is the game's, so its
  line is in the handoff below, and its pin PR adds it.
- The patch's class is every workspace root in this repository that builds
  `shuyi-app` with its default: the root, the template and the ten tutorial steps
  (`tools/outside-module` turns `shuyi`'s default off, and the other roots don't
  build the engine's backend). `check-devcontainers` found the tutorials.

**No clean split** past 1,000 counted lines: the default, the patch in every
root that builds it (template, tutorials, the book's tries) and their footprint
lines must land together, or `main` stops building a game or giving up stops
working.

**Handoff to the game** (its `engine-change` skill). Moving the pin past this
change switches Visions of Shuyi to the in-house sound, since its root names
`shuyi` and `shuyi-app` with their default features. Its root `Cargo.toml` must
add, at the same commit as the engine's crates (`cargo xtask engine-pin` should
move it with them):

```toml
[patch.crates-io]
quad-alsa-sys = { git = "https://github.com/ibasho-corp/shuyi-engine", rev = "<the pin>" }
```

What to listen for, on Windows first: music and effects at their volumes and in
time with what's on screen; a crossfade and a fade-out; a loop that comes round
without a click; voice clips and the music ducking under them; a sound the game
pauses by its handle resuming where it stopped; unplugging and replugging
headphones (the music comes back within a second); a system suspend holding
everything and giving it back; no crackle on a busy machine. Another window in
front, with the game paused and muted, still runs the music on silently: 3358
holds it, so that isn't a failure of this pin. A Mac needs macOS 14.2 or newer
(ADR-0142). Going back is `default-features = false` on both lines, with
`shuyi`'s default list written out.

Behaviour: shuyi, shuyi-app: a game's sound plays through the in-house mixer and CPAL's output by default, in place of quad-snd: sounds the game pauses by their handle, and everything a system suspend holds, are paused, not muted and running on; a loop region, a rate and a lost device are honoured as the in-house backend does. A game paused and muted without focus still runs its music on silently until 3358.
Behaviour: shuyi, shuyi-app: every build of a game with the default features needs its root `Cargo.toml`'s `[patch.crates-io] quad-alsa-sys` from the engine, which `shuyi new` writes; a game made before adds the line.
Behaviour: shuyi-app: a macOS game on the default features may not start before macOS 14.2 (CPAL's floor, ADR-0142).
Behaviour: shuyi, shuyi-app: a web build on the default features (`in-house-sound`) plays sound from an HTTPS page or one on `localhost` or a loopback address only (the in-house output is an `AudioWorklet`, which browsers give secure contexts alone); over plain HTTP from another host it runs silent and warns. A web build on quad-snd (the default features off) plays there as before.
Behaviour: shuyi, shuyi-app: a stripped release game is about 450 KB bigger on the default features (Snake on Windows: +459,264 bytes).
Behaviour: shuyi: a game that turns the default features off plays on quad-snd unless it names `in-house-sound` with the kits it keeps.

No break: no public item changed; the API check builds `shuyi-app` and `shuyi`
without their default features, as before.

Book: chapter 9, *Targets and export*, says how sound plays and how a game goes
back to quad-snd; `docs/platform-backends.md` says the same for a backend.

Skills: none, the skill pack names no line of a game's root `Cargo.toml`, and the
template's patch line carries its own comment saying why it is there.

Nick input: none.

Coordinated: 3901 (it edits site/content/learn/book/games-and-screens.md too; this PR changes one line there, the TOML example of a game that picks its kits, which gains `in-house-sound`; whoever lands second keeps both)
Coordinated: 3921 (#869 changes no lock file; its `update-locks` re-records the tutorial locks with `tutorial-steps --locks` and `--check`, and `gates --fast`'s sound footprint gate holds the footprint's quotes of them; the `ci.yml` hunks are apart, so either lands first)
Coordinated: 3926 (its `ci.yml` keeps `ci-result`'s line the footprint quotes, `web-render, sound-parity, sound-give-up, templates,`, as it is and puts its new export jobs outside the footprint's Cut of the sound jobs; its sound footprint gate passed)

Follow-ups: none
