---
id: "4726"
title: "Before 1.0 a release with a new feature is a minor one, and a patch holds bug fixes alone: the policy, the runbook and the tools that pick the version say so"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4726 — A new feature is a minor release

## Context

Nick, 2026-12-25 ([`docs/decisions.md`](../../docs/decisions.md),
`D-2026-12-25.3`): "we're doing semver... pre-1.0, a minor bump is breaking
or new feature, and patch is a collection of bugfixes". And
`D-2026-12-25.2`: Nick picks when a release goes out. A new feature on
`main` starts none and makes none due; this rule only gives the number of
the release he asks for.

[ADR-0254](../../docs/adr/0254-version-policy.md) says otherwise. Its §2
gives a patch when nothing breaks, "new features included", and its
alternatives reject "A minor release for each new feature". What follows it:

- `docs/releasing.md`: "the version is chosen from the `Breaking:` lines
  since the last tag";
- the `work-ticket` skill (§3), in the same words;
- the `security-release` skill (§2.2 and §5.1): a fix from `main` is the
  next patch unless the fix itself breaks;
- ADR-0152 §5, and three open tickets: 2028, 4703 and 4803.

0.1.0 is out, so the next release is the first one this rule decides.

## Nick input

None. He decided it (`D-2026-12-25.3`).

## Scope

**In:**
- **What a tool reads as a new feature.** A done ticket since the last tag
  whose front matter says `type: feature`. The changelog already lists those
  under *Added* (`crates/xtask/src/changelog.rs`), so a release whose notes
  have an *Added* part is a minor one. A bug's fix that adds a public item
  stays a bug's fix. A feature of this repository alone (the website, its
  workflows) counts too, unless reading the done tickets shows that this
  would make most fixes wait: then name the narrower test in the ADR.
- **An ADR** (`write-adr`) that amends ADR-0254 §2 and the alternative it
  rejected, and ADR-0152 §5. The next version, from 0.2.3:

  | Since the last tag | Next version |
  | --- | --- |
  | a `Breaking:` line, or the oldest Rust raised | 0.3.0 |
  | a new feature | 0.3.0 |
  | bug fixes alone | 0.2.4 |

  It says what follows: a game on `"0.2"` gets fixes alone on `cargo
  update`; ADR-0254 §4's old names live one minor release, so a minor that
  only adds counts as one, and the ADR settles whether that is long enough;
  and the agent eval runs before each minor (`D-2026-12-14.14`), so before
  more of the releases Nick asks for.
- **The rule in one function,** in `crates/xtask/src/changelog.rs` or beside
  it: from the tickets since a tag to `patch` or `minor`, with the tickets
  that made it so. No other code works it out again.
- **The guard:** `cargo xtask check-publish`, or the step of `release.yml`
  that compares the tag with the workspace's version, fails a tag whose
  version is a patch while that function says `minor`, and names the
  tickets. In a rehearsal it is a warning, as `game-green` is.
- **The words:** `docs/releasing.md`, the `work-ticket` and
  `security-release` skills.
- **The three open tickets:**
  - **Either order with 2028:** if 2028 is done, its release type for a 0.y
    patch becomes `patch`, with its tests; if not, 2028 writes it so.
  - **Either order with 4803:** if 4803 is done, its `next-version` calls
    this function, and a pending feature sends a security fix to the release
    branch as a pending break does; if not, 4803 does both.
  - **Either order with 4703:** if 4703 is done, its step in
    `docs/releasing.md` names this rule for the number to give; if not,
    nothing to do (4703 takes the number it is given).

**Out (do not do):**
- Raising the version, tagging or releasing.
- Any change to 0.1.0's texts.
- What 1.x promises: Nick's decision at 1.0.

## Implementation steps

1. Read the done tickets since `v0.1.0` and count the `type: feature` ones
   that no game would see. Settle the definition.
2. The ADR.
3. The function and its tests, then the guard in the release's `plan` job.
4. The docs and skills, then `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] The function gives a patch for bug fixes alone, and a minor for a
      feature, for a `Breaking:` line and for a raised Rust, naming the
      tickets (tests).
- [ ] A tag v0.2.4 with a feature since v0.2.3 is refused with the feature's
      ticket named, and v0.3.0 passes (tests); a rehearsal only warns.
- [ ] `git grep -n "from the .Breaking:. lines"` finds no page or skill that
      gives them as the only thing that decides the version.
- [ ] ADR-0254 names the ADR that amends it, and 2028, 4703 and 4803 agree
      with it.
- [ ] The completion notes have a `Guard:` line naming the release's check.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: the function over fake histories: fixes alone, a feature, a break,
  a raised Rust, and no ticket at all.
- Unit: the guard on a tag and in a rehearsal.
- `check-workflows` passes on `release.yml`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
