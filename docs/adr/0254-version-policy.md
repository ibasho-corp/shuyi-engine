# ADR-0254: The version policy: one 0.x version, a break is a minor release with a migration entry, and only the latest release gets fixes

- **Status:** Accepted
- **Date:** 2026-12-22
- **Related tickets:** 4248 (this), 2005 (the first release), 2028 (the
  version checked at the tag), 2035 (a moved golden value needs its
  line), 2110 (older saved forms read), 2236 (each release's formats kept
  as fixtures), 2517 (`shuyi upgrade`), 2523 (the upgrade skill), 2804
  (the changelog), 3455 (the change feed), 3907 (nothing deprecated
  before the first release)
- **Extends:** ADR-0152 §5 (how the `Breaking:` lines choose the next version); ADR-0038 §6 (what else needs a `Breaking:` line: formats, golden values, codes, stored records); ADR-0170 §2 (which release drops an old name); ADR-0192 §1 (the version policy it calls 2005's is this ADR)
- **Governs:** `Cargo.toml`, `README.md`, `SECURITY.md`,
  `docs/releasing.md`, `crates/assets/src/format.rs`,
  `crates/assets/src/golden.rs`, `crates/cli/src/contract/codes.rs`,
  `.claude/skills/work-ticket/`

## Context

The engine follows semver (Nick, `D-2026-11-14.1`), and its first release
is near. The pieces of a policy exist, each in its own ADR: how a break
in the API is found (ADR-0038), what shape a public type has so that it
can grow (ADR-0039), exact pins and a version that moves only at a
release (ADR-0152), the oldest Rust (ADR-0238), outside modules
(ADR-0192) and security fixes (ADR-0244). Several of them name "2005's
version policy", which nobody had written.

Three things had no rule at all: which version a set of `Breaking:` lines
makes, how long an old name lives, and what counts as a break where no
Rust type changed (a file format, a golden value, an exit code, a
player's saved settings).

Cargo reads a 0.x version so that `"0.2"` takes 0.2.1 and refuses 0.3.0
([Cargo's SemVer guide](https://doc.rust-lang.org/cargo/reference/semver.html)).
A break in a patch release therefore reaches a game on `cargo update`,
unasked.

## Decision

### 1. One version, 0.x while the API moves

`shuyi` and every `shuyi-*` crate share the workspace's one version,
pinned exactly to each other and published together (ADR-0152 §2). It
stays 0.x while the API moves. Going to 1.0 is Nick's decision, and it
brings a new ADR for what 1.x promises.

How often the engine releases is open: Nick is asked at 2005's sign-off,
and his answer goes in `docs/decisions.md`. Nothing here depends on it.

### 2. The next version comes from the `Breaking:` lines

At a release, read the tickets done since the last tag:

| Since the last tag | Next version, from 0.2.3 |
| ------------------ | ------------------------ |
| at least one `Breaking:` line | 0.3.0 |
| no `Breaking:` line, but the oldest Rust was raised (§8) | 0.3.0 |
| neither, new features included | 0.2.4 |

Ten breaks raise it once, as one does. The first release has no tag
before it and takes the workspace's version. A pull request never raises
the version (ADR-0152 §5), and 2028 checks at the tag that the version
chosen is large enough for what `cargo semver-checks` finds.

### 3. What a break needs

1. A `Breaking:` line and its `migration` block in the completion notes
   of the ticket that breaks (`tickets/README.md`, *Breaking changes*).
   ADR-0038 finds a break of the API; §§5–7 name the ones no tool on a
   pull request sees yet.
2. A pin bump in the game, a pull request of its own.

ADR-0039 keeps most changes from being breaks at all. A change that a
game sees without a break is a `Behaviour:` line (ADR-0108).

**`since` in a `migration` block** is the workspace's `version` on the
pull request's branch, which `cargo xtask changelog` checks. Until the
first release that is the version which first has the change. After it,
the workspace still says the last release's version while the next one is
being made, so `since` names the release the change came after. Which
release has it is read from the tags (the changelog) or the commits (the
change feed), never worked out from `since`.

### 4. Deprecate where a forwarder is cheap

A rename, a moved path (`pub use`) or a new parameter with a default
keeps its old name for one minor release:

```rust
#[deprecated(since = "X.Y.Z", note = "use `New`; see ticket NNNN's migration entry")]
```

- `since` is the same version as the `migration` block's.
- **The rule for when it goes:** a release still takes every name that
  was current in any release of the minor before it. A name deprecated
  in 0.3.0 may go in 0.4.0. One deprecated in 0.2.3 was current in
  0.2.0, so it stays through all of 0.3.x and may go in 0.4.0.
- The pull request that deprecates writes a `Behaviour:` line and the
  `migration` block. The one that removes the old name writes the
  `Breaking:` line, with a block of its own.

Any other break goes straight in, with its migration entry. So does a
field's rename, which Rust can't forward (ADR-0170 §3). Before a crate's
first release nothing is deprecated and the old name goes at once
(ADR-0195 §4).

### 5. The text formats

This covers each text format `Formats::standard()` registers, plus
keymaps, language packs, cinematics, `.map`, `.dlg`, target profiles and
`shuyi.ron`.

1. A field added with `#[serde(default)]` isn't breaking.
2. A renamed or removed field or value is still read for one more minor
   release, by §4's rule, even where the type has `deny_unknown_fields`.
   Its format lists the change, so that `shuyi check` can warn and
   `shuyi upgrade` can rewrite the file (2517 builds both; until then the
   old name is only read).
3. A change of meaning always comes with a new name.
4. Anything else is breaking, and its `Breaking:` line names the format
   and the field.

**Packs** (`.shuyipak`) are built from these files and are refused when
their version differs, never migrated (ADR-0023 §5): the game bakes them
again.

### 6. Golden values, problem codes and exit codes

- **Golden values** (`shuyi_assets::golden`). A changed or removed value
  is a break when it is in an engine crate's table, or in an example's
  table while that example's own `src/`, `files/`, `tests/records/` and
  `Cargo.toml` didn't change in the same pull request. A replay that
  plays differently is a break even when no API changed. 2035 makes CI
  ask for the line; until then its author writes it unasked.
- **Problem codes and the exit codes 0 to 3 are public** (ADR-0028). A
  code is never reused or renumbered, and a retired one keeps its page.
  Changing what an exit code means is a break. A new code is a
  `Behaviour:` line.
- **The tool contract** has a number of its own, and a break of it is a
  break of `shuyi-cli` (ADR-0150 §3).

### 7. What players keep

A game's players hold files the engine wrote: settings, key bindings,
the profile list, and the engine's other saved forms. A change to one of
these forms raises its version number.

Once 2110 is done, the new version reads the old one through a step.
Until then, a version the engine can't read is refused and never guessed
at: `PlayerKeys` falls back to the default keys with a warning, and
`Profiles` gives an error. A change that leaves an older form unread is
a break, with its `Breaking:` line, because a game's players lose
something. The settings have no version
number yet; 2110 gives them one.

### 8. Rust versions

The published crates build on the workspace's `rust-version`, which is
raised only for something the engine needs and never in a patch release
([ADR-0238](0238-the-published-minimum-rust-trails-the-pin.md)). The
README's status block names that version, so the pull request that raises
it changes the README too.

### 9. Fixes go to the latest release only

There are no backports and no long-term support release. A fix, a
security fix included, ships as the next version of every crate
(ADR-0244 §3). A game on an older version moves to the latest one to get
it. `SECURITY.md` says this to whoever reports a hole.

### 10. Outside modules

A module by someone else states the engine versions it builds with, in
its `shuyi` requirement and its README's table (ADR-0192 §2). Every 0.x
minor is a new version for it to state.

## Consequences

- A game that asks for `"0.2"` takes fixes and features on `cargo
  update`, and meets a break only when it changes that number.
- One small break makes the whole release a minor one, for every crate
  and every outside module. Breaks are cheaper gathered into one release.
- An old name costs a forwarder, and a test of it, for up to two minor
  versions.
- The breaks of §§5–7 rest on the author of the change until 2035, 2236
  and 2517 check them.
- A game that can't move to the latest release gets no fixes.
- `since` reads as an old version after the first release. The
  alternative was a version number no one has chosen yet.

## Alternatives considered

- **A version per crate.** Cargo would let a game mix crates that were
  never tested together, and most breaks reach several crates anyway
  (ADR-0152, ADR-0192).
- **Raising the version in the pull request that breaks.** Two open pull
  requests that both break would conflict or raise it twice, and `main`
  would name a version that doesn't exist (ADR-0152 §5).
- **A minor release for each new feature.** Cargo allows additions in a
  0.x patch, and a minor would keep the feature from every game that
  asks for `"0.2"`, though nothing broke.
- **Old names kept until 1.0.** Each is one more way to write the same
  thing, and agents copy the old ones from old code.
- **Fixes for the last two minors.** Every fix would be made, tested and
  released twice, with exact pins over every crate. One owner and his
  agents can't promise that.
