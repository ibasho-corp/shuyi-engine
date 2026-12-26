# ADR-0264: Before 1.0 a new feature makes a minor release, and a patch holds bug fixes alone

- **Status:** Accepted
- **Date:** 2026-12-26
- **Related tickets:** 4726 (this), 2028 (the version against crates.io), 4703 (raises the version), 4803 (a security patch from the last release)
- **Amends:** ADR-0254 §2 (a new feature makes a minor release, no longer a patch; its rejected alternative "A minor release for each new feature" is taken); ADR-0152 §5 (the version comes from the new features too, not from the `Breaking:` lines alone); ADR-0244 §3 (a security fix ships as the next version §1 gives for all that `main` holds, a patch only when that is bug fixes alone)
- **Governs:** `crates/xtask/src/changelog/bump.rs`, `docs/releasing.md`,
  `.github/workflows/release.yml`

## Context

ADR-0254 §2 gave a release with new features and no break a patch number,
as Cargo allows. Nick decided otherwise (`D-2026-12-25.3`): "pre-1.0, a
minor bump is breaking or new feature, and patch is a collection of
bugfixes".

The day after, he counted one feature, 3052, as a fix, so that the next
release stays 0.1.1 "as long as it doesn't break backward compatibility"
(`D-2026-12-26.1`): what a number says is a general rule he can set aside
for a release (`D-2026-12-26.2`).

Nothing held the version to either rule. The release workflow compared the
tag with the workspace's version only.

## Decision

### 1. The next version

From 0.2.3, by the tickets done since the last tag:

| Since the last tag | Next version |
| ------------------ | ------------ |
| a `Breaking:` line, or the oldest Rust raised (ADR-0254 §8) | 0.3.0 |
| a new feature | 0.3.0 |
| bug fixes alone | 0.2.4 |

Ten of them raise it once, as one does. The rule gives the number of a
release Nick asks for, and never makes one due (`D-2026-12-25.2`). What 1.x
promises stays open until 1.0.

### 2. A new feature is a done ticket of `type: feature`

Those are the tickets the changelog lists under *Added*. A bug's fix that
adds a public item stays a bug's fix, and an `infra` or `docs` ticket makes
no minor release.

A feature that no game sees counts too. There was no `feature` ticket since
v0.1.0 to judge by, so the 45 done last before it were read: about five are
of this repository alone (2884, 4704), and nearly every day that has one
has a feature that games see too. A narrower test would hardly change a
version, and would need a judgement on each ticket.

### 3. One function, and a check at the tag

`changelog::bump::causes` gives what makes the release after another a minor
one: each cause with its ticket, and whether it is a break or a feature. The
tickets are those of `tickets/done/` that a tag's tree lacks, by id. Nothing
else works the rule out again.

The features are counted since the last release tag, the breaks since the
first release of its minor (v0.2.0 for 0.2.x), as no patch of it may hold
one. So a tag that was refused for its break, and stayed, doesn't hide the
break from the next patch.

`cargo xtask check-publish --bump` prints the next version and the causes.
It then holds the workspace's version to them, when that version is a patch
of the release before it:

- **a break** is refused. In a rehearsal (`--rehearsal`) it is a warning;
- **a new feature** is a warning, on a tag too: Nick can set that row aside
  for a release (`D-2026-12-26.2`). That the tool warns rather than refuses
  is this ADR's reading of his words. The break's row isn't loosened by it.

`release.yml`'s `plan` job runs it before anything is built. A checkout
without the tags is an error, never a pass.

### 4. Old names still live one minor release

ADR-0254 §4 stands, and a minor release that only adds counts as one. A name
deprecated in 0.3.0 may go in 0.4.0, even if a feature alone made 0.4.0. Its
removal is a break with a migration entry, and a game meets either only when
it changes the number it asks for.

## Consequences

- A game that asks for `"0.2"` gets bug fixes alone on `cargo update`. To
  get a feature it changes that number.
- There are more minor releases, so an old name may live a shorter time, and
  outside modules have more versions to state (ADR-0254 §10).
- The agent eval runs before each minor release (`D-2026-12-14.14`), so
  before more of the releases Nick asks for.
- A security fix made while a feature or a break waits on `main` doesn't
  reach a game on `"0.2"` as a patch. 4803 ships it from the last release's
  tag.
- The check trusts the tickets: a break with no `Breaking:` line passes it.
  2028 compares the crates themselves with crates.io.

## Alternatives considered

- **A feature in a patch, as ADR-0254 had it.** Cargo allows it, and a game
  gets the feature unasked. Nick wants a patch to mean fixes.
- **Refusing a feature in a patch too.** 0.1.1 couldn't go out with 3052, or
  would need a switch to pass the check.
- **A list of the features Nick counted as fixes, read by the check.** A file
  to keep for a warning that stops nothing; `docs/decisions.md` has them.
- **Counting only features a game sees.** §2.
- **Reading the tickets by the commits since the tag, as the changelog
  does.** A later commit that names an old ticket would count it again.
