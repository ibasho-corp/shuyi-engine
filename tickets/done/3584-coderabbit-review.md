---
id: "3584"
title: CodeRabbit reviews every PR, quietly, and its comments are advice
type: infra
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: setup
completed: 2026-11-29
---

# 3584 — CodeRabbit reviews every PR, quietly, and its comments are advice

## Context

Nobody reads the engine's code before it merges: tests are the review
(`AGENTS.md` rule 6), and CI adds SonarCloud (ADR-0017), CodeQL, zizmor,
actionlint, clippy pedantic and mutation testing. None of those reads a
diff's logic the way a reviewer does. CodeRabbit, an AI reviewer, is free
for public repositories, and Nick installed its GitHub App on this
repository on 2026-11-29 to try it ([`docs/decisions.md`](../../docs/decisions.md),
*2026-11-29: CodeRabbit on the engine, as a trial*).

Left at its defaults it would fight the way this repository works:

- its high-level summary edits the PR's body, and the body is the squash
  message, with the `Follow-ups:`, `Breaking:` and `Behaviour:` lines the
  changelog and the game's watcher read (`work-ticket` §6);
- it replies on its own to every answer in its threads (`chat.auto_reply`),
  and the sessions keep Auto-fix with *address comments* on, so an agent's
  answer and the bot's reply would wake each other in a loop;
- it runs its own clippy, actionlint, markdownlint, yamllint and
  LanguageTool, which repeat or contradict CI's pinned tools;
- it reviews files no one writes by hand (snapshots, golden tables,
  schemas, `Cargo.lock`, the skill loaders, the book's made steps), and
  Dependabot's bumps, which `dependency-upkeep` works;
- it plans GitHub issues on its own, and the weekly `sonar` and
  `advisory` issues have their own skills.

Its rejection rate in the wild is high (a 2026 study of developers'
replies to its comments found wrong, redundant and out-of-scope
suggestions the main reason comments were turned down), so the agents
need a rule for a comment that is wrong.

## Nick input

**Setup:** done by Nick on 2026-11-29: the CodeRabbit GitHub App,
installed on `Zafnok/shuyi-engine`. The panel settings that the file
can't hold are in the PR's body.

## Scope

**In:**
- `.coderabbit.yaml` at the root: the review, chat, tools, knowledge base
  and issue settings above, each with why.
- How an agent treats a CodeRabbit comment: in `AGENTS.md` rule 6 and the
  `work-ticket` skill §6.
- ADR-0174, the choice and its alternatives; Nick's decision in
  `docs/decisions.md`.
- A follow-up ticket that judges the trial.

**Out (do not do):**
- No CI job, gate or required check on CodeRabbit: its status never
  blocks a merge.
- No CodeRabbit on the game repository (private: not free, and not this
  repository's to decide).
- No auto-approval, no labels, no reviewers assigned by the bot.

## Implementation steps

1. Write `.coderabbit.yaml` with the schema line
   (`# yaml-language-server: $schema=https://coderabbit.ai/integrations/schema.v2.json`):
   - `reviews.profile: chill`; `high_level_summary: false` (the body stays
     the author's); poem, sequence diagrams, effort estimate, related
     issues and PRs, suggested labels and reviewers, the fortune off;
   - `reviews.auto_review`: drafts off, `ignore_usernames: ["dependabot[bot]"]`,
     `ignore_title_keywords: ["Post:"]` (Nick's News posts);
   - `reviews.path_filters` leaving out what `cargo xtask pr-size` leaves
     out as written by a tool (`crates/xtask/src/pr_size.rs`, `classify`);
   - `reviews.tools`: `clippy`, `actionlint`, `markdownlint`, `yamllint`,
     `languagetool` off (CI runs the pinned ones, or the style is ours);
     `gitleaks`, `shellcheck` and `github-checks` on;
   - `reviews.finishing_touches.unit_tests` off;
   - `chat.auto_reply: false`, `chat.art: false`;
   - `knowledge_base.learnings.scope: local` (it reads `AGENTS.md` and the
     skills by default);
   - `issue_enrichment.planning.auto_planning.enabled: false`;
   - `tone_instructions`: plain, short, no praise.
2. `AGENTS.md` rule 6: CodeRabbit reviews each PR; its comments are advice.
3. `work-ticket` §6: how to answer one (fix a real one; answer a wrong one
   once, with why, and resolve the thread; never weaken a gate for one;
   no reply to its summary). Run `scripts/sync-agent-skills.ps1`.
4. ADR-0174 and its row in `docs/adr/README.md`.
5. The decision in `docs/decisions.md`.
6. The follow-up ticket (`write-ticket`): judge the trial after three
   weeks.

## Acceptance criteria

- [x] `.coderabbit.yaml` parses as YAML, uses only keys of the V2 schema,
      and carries each setting of step 1.
- [x] CodeRabbit reviews this PR and edits neither its title nor its body.
- [x] `AGENTS.md` and `work-ticket` say how a comment is answered.
- [x] ADR-0174 is indexed; the decision is recorded.
- [x] The follow-up ticket exists.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None in code: the file is read by CodeRabbit, which posts a comment on
  the PR when its configuration doesn't parse. This PR's own review is
  the check.

## Completion notes

- `.coderabbit.yaml` holds step 1's settings. It validates with no error
  against CodeRabbit's V2 schema (`schema.v2.json`, fetched 2026-11-29),
  and that schema rejects unknown keys. That proves the keys exist, not
  how CodeRabbit behaves: this PR's own review checks that.
- `AGENTS.md` rule 6 and `work-ticket` §6 say how an agent answers a
  comment (fix, answer once with why, or write a ticket). ADR-0174 records
  the choice, and `docs/decisions.md` records Nick's trial.
- Deviation: `issue_enrichment.auto_enrich` and `planning` are off too,
  not only `auto_planning`. With planning on, the weekly issues would
  still get a plan on request.
- Acceptance "CodeRabbit reviews this PR and edits neither its title nor
  its body" was checked on #714 after its review (6101923038): it
  reviewed on its own, with no manual trigger despite 0 stars, and the
  title and body were as opened. `high_level_summary_in_walkthrough` is
  on too (its own review's point), so a summary placeholder in a body
  sends the summary to the walkthrough instead.
- For Nick: the panel's settings that the file can't hold are in the
  PR's body.

Follow-ups: 3585
Book: none, nothing public changed: a review bot's settings.
Skills: none, no schema, template, format or problem code changed.
