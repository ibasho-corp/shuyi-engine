# ADR-0244: Security releases: a private fix, one patch version, a GHSA with a CVE, and a yank only of what is unsafe

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related tickets:** 3512 (this), 2005 (the first release, its
  `SECURITY.md` and its version policy), 3510 (a publish that stops part
  way), 3528 (Nick's answer on RustSec), 2028 (the version checked at the
  tag), 2016 (parked: a backup owner, a promised response time), 2020
  (the threat model for untrusted files), 2846 (the CRA page)
- **Extends:** ADR-0037 (when an advisory in a dependency becomes ours); ADR-0108 (a `Security:` line beside the `Behaviour:` line); ADR-0152 (a security fix is a patch release of every crate)
- **Governs:** `.claude/skills/security-release/`,
  `crates/xtask/src/changelog.rs`, `crates/xtask/src/tickets.rs`,
  `docs/releasing.md`

## Context

The engine reads files it can't trust: packs, maps, saves, and mods
through Rhai scripts (ADR-0093), and later messages from the network
(`shuyi-net`). A hole in that code is a real prospect, and until this
ADR nothing said how its fix is made and released.

What holds already:

- **One version.** Every engine crate is published at the workspace's one
  version, with exact `=` pins between them (ADR-0152). Only the latest
  0.x release is supported: no backports, no LTS (2005's `SECURITY.md`
  and its version policy).
- **Reports arrive privately.** Private vulnerability reporting is on for
  this repository (checked 2026-11-23 by 2005); a report lands as a draft
  advisory under the Security tab, never as a public issue.
- **No RustSec filing.** RustSec takes a new advisory only as a pull
  request or an issue on `rustsec/advisory-db`. `AGENTS.md` rule 12
  forbids both, and on 2026-11-28 Nick kept that for our own advisories
  too: "github advisory only", until the engine has users and stars
  (`docs/decisions.md`, *the first release's guards*, `D-2026-11-28.7`
  to `.9`).
- **Our dependencies' advisories** are ADR-0037's: the weekly check opens
  an `advisory` issue, worked with the `dependency-upkeep` skill.
- **The changelog** (`cargo xtask changelog`, 2804) reads `Breaking:` and
  `Behaviour:` lines (ADR-0108) from the done tickets' completion notes.
  It had no line for a security fix, though Keep a Changelog has a
  *Security* section.

What GitHub and crates.io do, read on 2026-12-19:

- **The temporary private fork.** A draft repository advisory can start
  one ("Start a temporary private fork", at the bottom of the advisory).
  Status checks do not run on its pull requests: CI and other
  integrations can't reach it. Its pull requests are merged all at once,
  by an admin of the advisory, with "Merge pull request(s)" on the
  advisory; GitHub enforces none of the target branch's protection
  rules, refuses a conflict, and allows one pull request per target
  branch. The merge may come before the advisory is published, and
  publishing deletes the fork
  ([GitHub docs, *Collaborating in a temporary private fork*](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/collaborating-in-a-temporary-private-fork-to-resolve-a-repository-security-vulnerability)).
- **The advisory's fields.** Each affected product has an ecosystem, a
  package, an affected range (`>= 0.2.0, < 0.2.1`, one range per
  product) and the patched versions; "Add another affected product"
  lists more packages in one advisory. Severity is a choice or a CVSS
  vector, and a CWE field names the weakness
  ([*Creating a repository security advisory*](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/creating-a-repository-security-advisory)).
- **The CVE.** GitHub is a CVE numbering authority. "Request CVE" (or the
  form's CVE choice) asks it for one without making the advisory public,
  and GitHub usually reviews the request within 72 hours. A published
  advisory is reviewed into the GitHub Advisory Database and may send
  Dependabot alerts; without a patched version those alerts have no
  safe version to offer
  ([*Publishing a repository security advisory*](https://docs.github.com/en/code-security/security-advisories/working-with-repository-security-advisories/publishing-a-repository-security-advisory),
  [*About repository security advisories*](https://docs.github.com/en/code-security/concepts/vulnerability-reporting-and-management/repository-security-advisories)).
- **A yank.** `cargo yank` takes a version out of the index for new
  resolves; a lockfile that holds it keeps working, and the file stays
  downloadable. It deletes nothing, and `--undo` puts it back
  ([`cargo yank`](https://doc.rust-lang.org/cargo/commands/cargo-yank.html)).
  crates.io deletes a whole crate only within 72 hours of its first
  publish, or when it has one owner, few downloads and no dependents
  (crates.io's *Policies*, read in its source on 2026-12-19). Our crates
  depend on each other, so a version is never deleted: a yank is all
  there is.

## Decision

1. **What counts.** A security release is for a hole that a hostile
   file, save, pack, map, mod or network message can reach in the
   engine's own published code: memory unsafety, a crash or a hang on
   input the engine says it handles (`docs/formats.md`, *Untrusted
   files*), or an escape from a script's sandbox. It is also for a
   published file that should never have shipped (a secret, a file under
   a license we can't ship). Anything else is an ordinary bug: a normal
   ticket and the next normal release. An advisory in a dependency stays
   ADR-0037's, and becomes ours only when the engine's own published
   code is exploitable through it; then it is both: the dependency's
   bump through `dependency-upkeep`, and this ADR's release and advisory
   for the engine.
2. **The fix in private.** The fix is made in the draft advisory's
   temporary private fork, never first in a public branch or PR. Its
   ticket is written there (`cargo xtask next-id ticket`, which reserves
   the id with a ref that names no hole), so the ticket and the fix go
   public together, at the merge. Rules 1 and 2 hold: one ticket, one
   pull request (GitHub allows only one per target branch anyway), with
   a regression test. CI doesn't run in the fork, so the session runs
   the full `cargo xtask gates` locally before the merge, and the merge
   commit's CI on `main` runs after it; a red `main` there is fixed
   before the tag.
3. **The release.** The fix ships as the next patch version of every
   engine crate, at the one version (ADR-0152), from `main` after the
   merge, through the release workflow 2005 writes
   (`.github/workflows/release.yml`), after Nick's go. Never a backport
   to an older 0.x: only the latest is supported. When the fix itself
   breaks the API, the release is the next 0.x minor with its
   `Breaking:` line, as any break.
4. **The yank.** Once the fixed version is on crates.io, every crate of
   each affected version is yanked, by the crates' owner, and only for a
   security hole or a version that can't be used safely. Not for an
   ordinary bug, and not for a break the API gate missed: that gets a
   patch release and a `Breaking:` line. A yank never removes a file,
   so a leaked secret is revoked or rotated, not yanked. A publish that
   stopped part way is `docs/releasing.md`'s (3510), whose half set is
   yanked for the same reason.
5. **The advisory.** A GitHub security advisory (GHSA) on this
   repository, with one affected product per affected crate (ecosystem
   Rust, the crate's name), the affected range (`>= <first affected>,
   < <fixed>`), the fixed version, a workaround if one exists, a CWE,
   and a severity. A CVE is asked for through the advisory's form.
   Publishing waits until the fixed version is on crates.io.
6. **Who hears.** The ticket's completion notes have one `Security:`
   line per fix, `Security: <crate>[, <crate>…]: <what was fixed, and
   the GHSA id>`, read like `Behaviour:` (ADR-0108) from the completion
   notes only. `cargo xtask changelog` lists them in a *Security*
   section before *Breaking changes*, in the Markdown (and so the
   release's News post) and in the Keep a Changelog output, and counts
   them in the post's description. The advisory says which games must
   rebuild and how: `cargo update` to the fixed version, then a new
   build.
7. **RustSec: nothing.** The GHSA is the advisory. No pull request or
   issue goes to `rustsec/advisory-db` or any other project (rule 12,
   `D-2026-11-28.7`). This is asked of Nick again once the engine has
   users and stars (`D-2026-11-28.8`); a session that sees users asks
   him.
8. **The runbook** is the `security-release` skill
   (`.claude/skills/security-release/SKILL.md`): the steps in order,
   from a private report to a closed advisory, with Nick's clicks and
   his go.

## Consequences

- A reported hole has one path, written before it is needed, and the
  fix and its ticket stay private until the release.
- The fork has no CI: the full gates run on a machine before the merge,
  and `main`'s CI after it. A hole that needs CI-only checks (the
  mutants, the web build) is checked after the merge, before the tag.
- Projects that check RustSec (`cargo audit`, `cargo deny`) don't hear of
  our advisories until Nick says so; Dependabot users do, through the
  GitHub Advisory Database.
- A game holding an affected version in its lockfile keeps building with
  it after the yank: the advisory and the News post are what tell it.
- `CHANGELOG.md` and the News post carry a *Security* section only for a
  release that has a `Security:` line.

## Alternatives considered

- **Fix in a public PR with a vague title.** The diff shows the hole
  before the release, and the PR's tests point at it.
- **Yank every version before the fix.** Every 0.x release has the
  latest-only policy anyway, and a yank of versions that don't hold the
  hole would break new resolves for nothing.
- **Yank only the crate with the hole.** The crates pin each other
  exactly (ADR-0152), so a set with one crate yanked resolves to nothing
  for a new game; every crate of the version goes, as in 3510's half
  set.
- **File with RustSec as well.** Nick chose the GitHub advisory only
  (`D-2026-11-28.7`), and a PR or an issue on another project breaks
  rule 12.
- **A *Security* line under *Fixed*.** Keep a Changelog has its own
  *Security* section, and a reader looking for holes looks there first.
