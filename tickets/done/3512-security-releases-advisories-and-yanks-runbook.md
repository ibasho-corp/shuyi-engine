---
id: "3512"
title: Security releases, advisories and yanks follow a written runbook
type: infra
milestone: MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 3512 — Security releases, advisories and yanks follow a written runbook

## Context

The engine reads files it can't trust: packs, maps, saves, and mods
through Rhai scripts (ADR-0093). So a security fix is a real prospect.
Today nothing says how one is made and released.

What exists, checked on 2026-11-23:

- 2005 (open, MVP) writes `SECURITY.md`: the latest 0.x release only,
  no backports or LTS; reports through the Security tab's "Report a
  vulnerability", never a public issue; best-effort response time. Its
  version policy ADR gives `shuyi` and every `shuyi-*` crate one
  version. Its release workflow (`.github/workflows/release.yml`, not
  written yet) publishes on a tag, after Nick's go.
- 2028 (open) checks each release against crates.io, and its **Out**
  says: "Yanking or fixing a version already published".
- 2016 (parked) holds the backup owner and the response-time question.
- ADR-0037 and the `dependency-upkeep` skill handle advisories in our
  dependencies. Nothing handles an advisory in our own crates.
- `grep -rni yank tickets docs/adr` finds only 2005's sign-off line,
  2016 and 2028. `grep -rni rustsec tickets/open docs/adr` finds only
  ADR-0037 and three `deny.toml` ignores.
- `cargo xtask changelog` (`crates/xtask/src/changelog.rs`, ticket
  2804) has sections for breaking changes, behaviour changes (ADR-0108,
  `behaviour_lines` in `crates/xtask/src/tickets.rs`), Added, Changed
  and Fixed. It has no Security section, which Keep a Changelog has.

Missing, then: when to yank and when not; whether a yank covers one
crate or the whole version; how to fix a reported hole without showing
it first in a public PR; how to publish a GitHub Security Advisory
(GHSA) and ask GitHub for a CVE; how players and the game hear of it;
and how the advisory reaches RustSec, the database `cargo audit` and
`cargo deny` read (our own weekly check, ADR-0037, included).

RustSec takes advisories as a pull request or an issue on
`rustsec/advisory-db` (its contributing page lists no email,
2026-11-28). AGENTS.md rule 12 and the
[decision of 2026-11-10](../../docs/decisions.md#2026-11-10-no-prs-or-issues-on-other-projects)
forbid a PR or an issue on another project, and on 2026-11-28 Nick
kept that for our own advisories too: "github advisory only", until
the engine has users and stars (`docs/decisions.md`, *the first
release's guards*).

**Milestone:** MVP. Nick put it in the MVP on 2026-11-28 (`docs/decisions.md`, 2026-11-28, *the first release's guards*), and 2005 waits for it.

Source: the blind-spot audit of 2026-11-23 (proposed ticket 84).

## Nick input

None for this ticket. The runbook it writes has Nick's steps in it (his
go before a security release is tagged, and his clicks to publish the
advisory and ask for the CVE), as 2005's release has.

**RustSec (from 3528, done):** the skill's RustSec step says the
advisory is published as a GHSA in this repository only, and nothing
goes to `rustsec/advisory-db` by PR or issue (rule 12, Nick's answer
of 2026-11-28). It says this is asked again once the engine has users
and stars.

## Scope

**In:**
- An ADR, *Security releases: a private fix, one patch version, a GHSA
  with a CVE, and a yank only of what is unsafe*. It decides:
  - **What counts:** a hole a hostile file, save, mod or network
    message can reach (memory unsafety, a crash or hang on input the
    engine says it handles, a sandbox escape from a script), or a
    published file that should never have shipped. An ordinary bug is a
    normal ticket, not a security release.
  - **The fix in private:** the advisory's temporary private fork, with
    its ticket file written there, so the ticket and the fix go public
    together. Rules 1 and 2 still hold: one ticket, one PR.
  - **The release:** a patch release of every crate at the one version
    (2005's policy), never a backport, since only the latest is
    supported.
  - **The yank:** every crate of each affected version, once the fixed
    version is on crates.io, and only for a security hole or a version
    that can't be used safely. Not for an ordinary bug, and not for a
    break the API gate missed (that gets a patch release and a
    `Breaking:` line). A yank never removes a file, so a leaked secret
    is revoked, not yanked.
  - **The advisory:** a GHSA in this repository, with the affected range
    (`>= X, < fixed`), the fixed version and a workaround if one exists,
    and a CVE asked for through GitHub's advisory form.
  - **Who hears:** the News post (2804's release post, from the
    `Security:` lines below), and a line in the GHSA saying which games
    must rebuild and how.
  - **RustSec:** nothing, the GHSA only (see *RustSec* above).
- A skill, `.claude/skills/security-release/SKILL.md`, the runbook: the
  steps in order, from a private report to a closed advisory, with the
  stop where Nick says go. Its Codex loader from
  `scripts/sync-agent-skills.ps1`.
- A `Security:` line in a ticket's completion notes, read like
  `Behaviour:` (`notes_lines`), which `cargo xtask changelog` lists in a
  *Security* section before *Breaking changes*, in both the Markdown and
  the Keep a Changelog output. `tickets/README.md` and the `work-ticket`
  skill say when to write one.
- **Either order with 2005:** if 2005 is done, add to `SECURITY.md` one
  line on how a fix is released (a patch release of every crate, a GHSA,
  affected versions yanked) linking the ADR, and have the skill name
  `release.yml` as the publish step; if not, 2005 adds that line when it
  writes `SECURITY.md`, and the skill names the release workflow 2005
  writes.
- **Either order with 2846:** if 2846 is done, add a link to this
  ticket's ADR in `docs/cyber-resilience.md`'s *What the engine gives
  you* section (how a security fix is made and released); if not,
  nothing to do (2846 links the ADR). The SBOM and the CRA page are
  2846's.
- No public Rust type changes; ADR-0039 doesn't apply.

**Out (do not do):**
- A publish that stops part way (resume, or the next patch and a yank
  of the half set): 3510's runbook, `docs/releasing.md`. This ticket's yank and
  security-release runbook links it.
- Checking a release against the last version on crates.io: 2028.
- A backup crates.io owner, a successor, and a promised response time:
  2016, parked.
- The community files, the issue forms and the rest of `SECURITY.md`:
  2005 and 1132 (parked).
- The threat model for untrusted files, and fuzzing: 2020.
- Advisories in our dependencies: ADR-0037 and the `dependency-upkeep`
  skill, unchanged. The runbook says when one becomes ours: only when
  the engine's own published code is exploitable through it.
- Opening a PR or an issue on `rustsec/advisory-db` or any other
  project (rule 12; Nick kept it for our own advisories on
  2026-11-28).
- Backports or an LTS line: 2005's policy is latest only.

**Estimated size:** about 900 lines (code 120, tests 220, docs 560).

## Implementation steps

1. Read 2005's version-policy ADR if it exists, ADR-0037, ADR-0108,
   2005's `SECURITY.md` section and the decision of 2026-11-10. Check on
   the day, in GitHub's docs: how a temporary private fork merges,
   whether Actions run there, and how a CVE is asked for. Check
   crates.io's policy on yanks. Cite what you read in the ADR.
2. Write the ADR (`write-adr` skill), with the decisions listed in
   Scope. If 2005's ADR exists, this one amends it on fixes; if not,
   it stands alone, and 2005's ADR cites it.
3. Write `.claude/skills/security-release/SKILL.md`:
   1. A report arrives (the Security tab). Answer it privately. Decide
      with the ADR whether it counts; if not, say so to the reporter and
      write a normal ticket.
   2. Nick opens a draft GHSA and its temporary private fork (exact
      clicks, `https://github.com/ibasho-corp/shuyi-engine/security/advisories`).
   3. In the fork: `cargo xtask next-id`, the ticket, the fix, a
      regression test, a `Security:` line in its notes. If CI doesn't
      run there, run `cargo xtask gates` locally before the merge.
   4. Nick says go. Merge, raise the patch version, tag; the release
      workflow publishes every crate.
   5. Nick publishes the GHSA and asks for the CVE. Then yank every
      crate of each affected version (`cargo yank --version X.Y.Z
      <crate>`, by the owner), as the ADR allows.
   6. RustSec: nothing; the GHSA is the advisory (Nick, 2026-11-28).
   7. Check the News post lists the fix, and tell the reporter.
   8. A dependency's advisory: hand it to `dependency-upkeep` unless the
      engine's own code is exploitable through it.
4. Run `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.
5. `crates/xtask/src/tickets.rs`: `security_lines`, over `notes_lines`
   with `"Security:"`, beside `behaviour_lines`.
6. `crates/xtask/src/changelog.rs`: read the lines into each release and
   write a *Security* section first in `notes` (Markdown and Keep a
   Changelog).
7. `tickets/README.md`, after the `Behaviour:` text, and the
   `work-ticket` skill's notes step: when a `Security:` line is written
   and its shape (`Security: <crate>[, <crate>…]: <what was fixed, and
   the GHSA id>`).
8. If 2005 is done, add the `SECURITY.md` line (Scope). If 2846 is
   done, link the ADR from `docs/cyber-resilience.md` (Scope). Link
   3510's runbook for a half-finished publish (`docs/releasing.md`) from the skill's yank
   step.

## Acceptance criteria

- [x] An ADR in `docs/adr/` decides what counts, the private fix, one
      patch version of every crate, when to yank and when not, the GHSA
      and CVE, who hears, and the RustSec route; the ADR index lists it
      (ADR-0244; the adr-index bot writes its row on `main` at the merge,
      ADR-0182).
- [x] `.claude/skills/security-release/SKILL.md` walks from a report to
      a closed advisory, names each of Nick's clicks with its URL, and
      `scripts/sync-agent-skills.ps1 -Check` passes.
- [x] No step of the skill opens a PR or an issue on another project.
- [x] A done ticket with `Security: shuyi-assets: …` gives a
      *Security* section with that line in `cargo xtask changelog`,
      before *Breaking changes*, in both formats; a release with none
      has no such section.
- [x] A `Security:` line outside the completion notes is not read.
- [x] `tickets/README.md` and the `work-ticket` skill describe the line.
- [x] If 2005 is done, `SECURITY.md` links the ADR. If 2846 is done,
      `docs/cyber-resilience.md` links it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `security_lines` reads the completion notes only, with and
  without a `- ` marker and a CR before the LF, and not a `Breaking:`
  or `Behaviour:` line.
- Unit: `changelog` over a fake history: a release with a `Security:`
  line has the section first; one without has none; the Keep a
  Changelog output names it `### Security`.
- Integration: `scripts/sync-agent-skills.ps1 -Check` and the docs
  map's check (`cargo xtask check-docs`) pass with the new skill.

## Completion notes

- **The ADR,** [ADR-0244](../../docs/adr/0244-security-releases.md):
  what counts, the fix in the draft advisory's temporary private fork,
  the next patch of every crate (never a backport), the yank of every
  crate of each affected version once the fix is live, a GHSA with a
  CVE, who hears (a `Security:` line, the News post, the advisory), and
  no RustSec filing (`D-2026-11-28.7`). It extends ADR-0037, ADR-0108
  and ADR-0152, and stands alone: 2005's version-policy ADR isn't
  written yet, and 2005 cites this one.
- **The runbook,** `.claude/skills/security-release/SKILL.md`, from a
  private report to a closed advisory, with Nick's clicks on
  `https://github.com/ibasho-corp/shuyi-engine/security/advisories`,
  his go before the merge and the tag, and his `cargo yank`. Its Codex
  loader is from `scripts/sync-agent-skills.ps1`, and `-Check` passes.
  No step opens a PR or an issue on another project.
- **The `Security:` line:** `security_lines` in
  `crates/xtask/src/tickets.rs`, over `notes_lines`. `cargo xtask
  changelog` lists the lines in a *Security* section first, in the
  Markdown (and the News post) and the Keep a Changelog output, and
  counts them in a post's description ("1 security fix"). Its shape is
  in `tickets/README.md` (*Security lines*) and the `work-ticket`
  skill's notes step. `docs/releasing.md` points at the runbook
  (the docs map's row for it covers releases).
- **Checked on the day** (2026-12-19), and cited in the ADR: GitHub's
  docs on the temporary private fork (no status checks run there; the
  advisory merges its one pull request per branch with no branch rule
  enforced), on the advisory's fields and the CVE request (usually
  answered within 72 hours), and on publishing; `cargo yank`'s page;
  crates.io's policies (a whole crate is deleted only under narrow
  conditions, never a version). RustSec was not checked again: Nick's
  answer stands.
- **Deviations:**
  - The ticket was 26 days old. Checked against `main`: 2005 and 2846
    are still open, so `SECURITY.md` and `docs/cyber-resilience.md`
    don't exist, and their *if not* branches were taken: 2005 adds the
    `SECURITY.md` line, and 2846 links ADR-0244 from its page. Their
    clauses now say so (**From 3512 (done)**), and 2028's **Out** line
    names ADR-0244. 2849 is left as it was: 3529 (#1075) rewrites it,
    and it no longer writes `SECURITY.md`. 3528 (done) settled RustSec before this
    ticket started, as its text already said.
  - Not in the steps: the changelog counts the security fixes in a
    News post's description, beside its breaking changes, and the
    runbook keeps the release smoke test for a security release, as
    Nick asked for every release (`D-2026-11-28.1`).
  - Because CI can't run in the private fork, the runbook runs the full
    `cargo xtask gates` locally before the merge, not only `--fast`,
    and checks `main`'s CI on the merge commit before the tag.
- **For Nick:** a security release has four steps of yours: open the
  draft advisory and its private fork, say go, click *Merge pull
  request(s)* and then *Publish advisory* (and *Request CVE*), and run
  `cargo yank` for each crate of each affected version.
- **Local build:** the machine's commit charge was nearly full (2 to 7
  GB free of 64) while this ran; rustc crashed with
  `STATUS_STACK_BUFFER_OVERRUN` building `windows`, `shuyi-ui` and
  `shuyi-cli`. `cargo clean -p` of those crates and a build with one
  job (`CARGO_BUILD_JOBS=1`) passed.

- `docs/decisions.md`'s entry of 2026-12-16 (`D-2026-12-16.4`) still
  lists 3512 among what 2005 waits for, and the ticket lint warns. It is
  Nick's dated record, left as written, as for 2359, 3044, 3284 and 3511
  in the same list.

Book: none, no public API changed: the changelog and the runbook are the
repository's own tools, and the book doesn't describe either.

Skills: none, no schema, template, format or problem code changed; the
new skill is the repository's (`.claude/skills/`), not the shipped pack.

Follow-ups: none

No ticket: the change feed (3455) carries no `Security:` line, as it
carries the changes a game must adapt its code to; a security fix needs
a rebuild, which the advisory, Dependabot and the News post carry.
