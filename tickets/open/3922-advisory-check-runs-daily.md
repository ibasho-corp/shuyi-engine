---
id: "3922"
title: The advisory check runs daily, not weekly
type: infra
milestone: After MVP
model: haiku-4.5 / gpt-6-luna
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3922 — The advisory check runs daily, not weekly

## Context

`.github/workflows/security.yml` (ticket 2011, ADR-0037 §3) runs
`cargo deny check advisories` on Mondays at 06:00 UTC and files an
`advisory` issue on a failure. An advisory published on a Tuesday
reaches the queue up to six days later; until then the first sign is a
PR's red `lint` and `fuzz` jobs, as on #852 (2026-12-11, three
advisories against `serde_json`). The job takes about a minute.

## Nick input

None.

## Scope

**In:**
- `security.yml`'s schedule becomes daily (`0 6 * * *`); its header
  comment, its label's description ("found by the weekly check") and
  its issue body ("The weekly advisory check failed") say daily.
- A short new ADR (the `write-adr` skill), `- **Amends:** ADR-0037 §3
  (the advisory check runs daily)`, `- **Governs:**
  `.github/workflows/security.yml``. ADR-0037's own text is not
  rewritten: its changed-by link is generated (ADR-0205).
- The pages that call this check weekly say daily: `AGENTS.md` (the
  rule 1 exceptions' "weekly advisory check"), the `dependency-upkeep`
  skill (its description and *An `advisory` issue*), and any other match
  of `grep -rn "weekly advisory\|weekly check" docs .claude/skills
  .github AGENTS.md site`. Left as they are: ADR-0037 (its title, file
  name and text), the generated `docs/adr/README.md` row, and every
  "weekly" about Dependabot or Scorecard.

**Either order with 3919:** if 3919 is done, the issue's title and body
live in `tools/advisory-issue.md` and the label's description beside
them (3919's steps say where): change "weekly" there too, and add
`tools` to the grep; if not, nothing to do (3919 carries this ticket's
text into the file when it moves it).

**Out (do not do):**
- A local check (3920), the issue's filing (3919), the tutorial locks
  (3921).
- Running it on pushes to `main` (`ci.yml`'s `lint` job already does).

## Implementation steps

1. Change the cron and the comment in `security.yml`.
2. Write the ADR (`cargo xtask next-id adr`), update the pages; run
   `pwsh -File scripts/sync-agent-skills.ps1`.
3. Leave the issue step's behaviour as is: on a daily run a failure
   still comments once a day on the open issue, which is the queue
   working.

## Acceptance criteria

- [ ] `security.yml` runs daily at 06:00 UTC.
- [ ] No page calls the advisory check weekly (`grep` above, the matches listed in the completion notes), apart from the records Scope keeps: ADR-0037 and its generated `docs/adr/README.md` row.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: a schedule change (zizmor and `check-docs` read the workflow and the ADR).

## Completion notes

