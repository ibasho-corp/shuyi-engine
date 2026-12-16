# ADR-0233: CodeRabbit reviews on request, once, the PRs that add an ADR and change code

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 3585
- **Amends:** ADR-0174 §1 (automatic reviews are off; a review runs only when an agent asks for one); §4 (the trial is judged: CodeRabbit stays, on its free plan, on request)
- **Governs:** `.coderabbit.yaml`, `.claude/skills/work-ticket/SKILL.md`

## Context

ADR-0174 set CodeRabbit to review every PR, as a trial on its paid
plan's trial. That trial ended on 2026-12-15. The repository is now on
CodeRabbit's free open-source plan, whose limits are set per repository
by its stars
([Plans and pricing](https://docs.coderabbit.ai/management/plans#rate-limits),
read 2026-12-15):

- **Under 10 stars, no automatic review.** A review starts only on
  `@coderabbitai review` (or `full review`). The repository has 0.
- **One review an hour at our count.** The plan gives 1 to 10 an hour
  by stars. CodeRabbit's *Review limit reached* comments on #984 and
  #995 said the one review available was used, with the next in 47 to
  55 minutes.
- **Every push counts.** The opening push, each later push to an open
  PR, a force-push, GitHub's *Update branch* and each
  `@coderabbitai review` or `resume` spend one review each
  ([Review rate limits](https://docs.coderabbit.ai/management/rate-limits),
  *What counts as a review event*).

The repository merged 553 PRs from 2026-11-15 to 2026-12-15, about 18
a day, with a median of 4 commits each. One review an hour can't follow
that. Nick weighed the paid plans and turned them down (a per-seat plan
may move to usage-based pricing, which he never buys), and kept the
free plan with a strict rule: big changes get a review, bug fixes
don't (`docs/decisions.md`, *2026-12-15*).

"Big" needs a test a session can apply without judgment. Over the same
month:

| Test | PRs | A week |
|---|---|---|
| The PR adds an ADR | 109 | about 25 |
| It adds an ADR and changes code (`crates/`, `templates/`, `examples/`) | 98 | about 23 |
| `type: feature` or `decision` ticket | 194 | about 45 |
| 600 counted lines or more | 278 | about 65 |

## Decision

1. **A PR gets a CodeRabbit review if and only if it adds a file under
   `docs/adr/` and changes a file under `crates/`, `templates/` or
   `examples/`.** An ADR is what the `write-adr` skill asks for on a new
   pattern, file format, widely used dependency, crate or public API
   shape, or a changed ADR: the changes a second reading pays for. The
   code half leaves out an ADR of process alone (a skill, a config, a
   rule), which CodeRabbit can't judge: it finds bugs in code, and a
   policy is Nick's. A bug fix that needs an ADR and changes code gets
   one; a feature without an ADR doesn't. Ticket type and size don't
   count.
2. **Once per PR, on request.** The session posts `@coderabbitai review`
   once, after the PR's last planned push, with the fast gates green.
   It never posts `@coderabbitai resume`, and never asks again after a
   fix push. A *Review limit reached* answer is left as it is: no retry,
   no wait.
3. **Never** for Dependabot, a `sonar` batch, a `Post:` PR, an
   `Indexes: refresh` commit or a Crew pin PR, unless it meets 1.
4. **Automatic reviews are off** in `.coderabbit.yaml`
   (`reviews.auto_review.enabled: false`), so the rule holds when the
   star count passes 10, and on a paid plan. Manual commands still run
   a review at the file's other settings.
5. ADR-0174's other parts stand: the quiet settings, its comments as
   advice (§2) and never a gate (§3).

## Consequences

- About 23 reviews a week, within one an hour. Two such PRs in one hour
  wait an hour for the second.
- Most PRs get no AI reading of their diff. Tests remain the review
  (`AGENTS.md` rule 6), as they were before CodeRabbit.
- Fewer Auto-fix wake-ups: no review, no comments to answer.
- The rule is in the work-ticket skill (§6), read by every harness, and
  no tool checks it was followed. A missed request costs a review not
  had; an extra one costs one hour's allowance.
- Shuyi Crew applies its own rule in its own repository (it has no
  ADRs); its free allowance is counted apart from the engine's.

## Alternatives considered

- **A paid seat (Essentials, $24–30 a month):** 5 reviews an hour, but
  shared by both repositories under one developer and throttled by the
  week's use, and CodeRabbit now sells usage-based plans to new
  organizations. Nick declined.
- **Remove CodeRabbit:** considered and taken back by Nick the same day.
  The free plan costs nothing, and the reviews of ADR PRs are wanted.
- **A Claude review in CI on Nick's subscription:** no new vendor, but
  it shares his plan's usage with his sessions, and a workflow to keep.
- **Every PR that adds an ADR:** Nick's first form of the rule. It
  also picked ADRs of process alone, such as this one's own PR, where a
  review of the diff has no code to read.
- **Feature tickets, or a line count, as "big":** both pick roughly
  twice as many PRs as the allowance gives, and a line count rewards
  long diffs, not new design.
- **A CI job that posts the request:** exact, but CodeRabbit's handling
  of a bot's command isn't documented, and the job would be a gate-like
  piece for an advisory reviewer.
