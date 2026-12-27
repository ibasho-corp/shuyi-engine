# ADR-0265: Each release checked against the last version on crates.io

- **Status:** Accepted
- **Date:** 2026-12-26
- **Related tickets:** 2028 (this), 2005 (the first release), 2010 (the
  pull request's check), 4248 (the version policy), 4726 (a feature in a
  patch)
- **Extends:** ADR-0038 §9 (the baseline it left to the first release); ADR-0254 §2 (the check of the version at the tag); ADR-0251 (a job before the draft)
- **Governs:** `crates/xtask/src/release_api.rs`,
  `crates/xtask/src/release_api/`, `.github/workflows/release.yml`

## Context

ADR-0038's check compares each pull request with its base. A release is
another question. The version is picked by hand (ADR-0254 §2), and Cargo
takes 0.2.1 for a game that asks for `"0.2"`, so a break in a patch
reaches that game on `cargo update`. A pull request merged on a stale base
was also checked against a `main` that no longer exists, and nothing
checks the sum of the pull requests since the last release.

Found with the pinned `cargo-semver-checks` 0.51.0 on `shuyi-core` against
0.1.0 (the captures are in `crates/xtask/tests/fixtures/api/release/`):

- `check-release -p <crate> --baseline-version <v>` downloads `<v>` from
  crates.io and lints the workspace's crate against it.
- An explicit `--release-type`, `patch` too, is taken as given ("assume
  patch change"), whatever the manifests' versions are.
- The `Summary` line says `semver requires new major version` or
  `semver requires new minor version`, with a count of each. A minor ask
  comes on a 0.x crate too: an item newly `#[deprecated]` asks for one.

## Decision

`cargo xtask release-api [--version <X.Y.Z>] [--summary <file>]` checks
the release's version, by default the workspace's, and `release.yml`'s
`release-api` job runs it before the `draft` job.

1. **What is checked:** every crate of `API_CRATES`, with its features
   there, but those of `UNCHECKED`, which are listed as not checked.
2. **The baseline:** the newest version in crates.io's sparse index below
   the release's that is not yanked, not a pre-release and not 0.0.0 (a
   name holder). `--features` holds for both sides, so a feature is passed
   only when the workspace's manifest and the published one both have it.
3. **A crate with no baseline** is new: a notice, and no failure.
4. **The release type** comes from the two versions by Cargo's rules (the
   baseline's leftmost non-zero part acts as the major) and is passed as
   `--release-type`, not derived by the tool from the manifests: so
   `--version` asks about a version before `Cargo.toml` names it, and the
   rule is code that tests read.
5. **The verdict.** A finding fails the command, naming each crate, lint
   and item and the smallest version that passes; all crates share one
   version (ADR-0254 §1), so the release needs the largest of them. One
   exception: on a 0.y patch, a crate whose run asks only for a minor
   breaks nothing, and is a warning. That reads Nick's decision of
   2026-12-26 that a release's number follows general rules and that a
   patch is right while it keeps backward compatibility
   (`D-2026-12-26.1`, `.2` in `docs/decisions.md`); the decision says
   nothing of the tool's asks, and this reading is the engine's. A new
   feature in a patch is ADR-0264's check, not this one's.
6. **No verdict is never a pass:** a run that fails without naming a
   break, or an index that answers neither 200 nor 404, fails the command.
7. **A refused release publishes nothing:** the job comes before the
   draft. Raise the workspace's version and tag again. In a rehearsal the
   refusal is a warning.
8. **A wrong finding is not argued away:** the release takes the larger
   version, with no issue on the tool's project (ADR-0038 §7, as ADR-0105
   amends it).

## Consequences

- A version too small for a break the tool sees can't be published by the
  tag's run.
- The job builds every crate twice with no cache, so it adds minutes to a
  release.
- Breaks the tool can't see (formats, golden values, codes) still rest on
  their `Breaking:` lines (ADR-0254 §§5–7).
- The check needs crates.io: an outage stops a release.
- The verdict is that of the job's moment. `publish` compiles nothing
  beside its token (ADR-0258) and doesn't ask again, so it holds because
  releases go out one at a time, each after the latest (ADR-0254 §9).

## Alternatives considered

- **Let the tool derive the release type from the manifests.** `--version`
  would need an edit of `Cargo.toml`, and the rule would be the tool's.
- **Fail every ask.** A patch that only deprecates a name would be
  refused, though it breaks nothing.
- **A listing diff against crates.io.** It needs a nightly and the
  published source, and each pull request's summary showed its listing.
- **release-plz.** It owns versions and publishing, which `release.yml`
  and ADR-0254 already decide.
