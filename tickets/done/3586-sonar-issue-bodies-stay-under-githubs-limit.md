---
id: "3586"
title: A Sonar batch's issue body stays under GitHub's limit, and one batch that fails to sync doesn't stop the others
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 3586 — A Sonar batch's issue body stays under GitHub's limit

## Context

Found in the review of 3554 (#730). `tools/sonar-triage/sonar-triage.ps1`
writes one table row per finding in an issue's body (`Format-IssueBody`,
about lines 492–545), with no bound. GitHub refuses a body over 65,536
characters. Until 3554, `-MaxFindingsPerIssue` (25) kept every body
small. A `policy.jsonc` entry with `"split": false` (3554) now keeps a
rule's batch whole, however many findings: a batch of about 150 findings
with long messages passes the limit.

`Invoke-Gh` throws on a nonzero exit, and `Sync-GitHubIssue` doesn't catch
it. So one refused body stops the whole `-Apply`, and the batches after
it, the sub-issue links and the closing of stale issues don't run.

## Nick input

None.

## Scope

**In:**

- `Format-IssueBody` stays under GitHub's limit, with a margin. Past it,
  the table lists as many rows as fit and then one line: how many more
  findings there are, and names each one left out: its file and line,
  one short line each. A link alone can't do it: a part of a file cut by
  line shares its file and rules with its siblings, so any filter lists
  theirs too. If even those lines don't fit, the body names the first
  and last left out (file and line) and how many lie between, and adds a
  SonarCloud link that lists the batch's findings at least: the rule's
  for a rule batch, one filtered by files and rules (`files=` and
  `rules=` on `/project/issues`) for a file or long-tail batch, and the
  hotspot list (`/project/security_hotspots`, filtered by file) for
  security hotspots, whose `securityhotspot:<category>` keys are the
  script's labels, not SonarCloud rules. Each link is checked against
  SonarCloud before it is used.
- `Sync-GitHubIssue`: a batch whose create or edit fails is reported, by
  key and error, and the run goes on with the others. The run then exits
  nonzero, so the weekly workflow shows the failure.
- `tools/sonar-triage/README.md` says both.

**Out (do not do):**

- Changing `-MaxFindingsPerIssue`, or which rules are kept whole.

**Estimated size:** about 200 lines (script 120, docs 30, a dry run in
the notes in place of tests: the script has no test harness).

## Implementation steps

1. Measure the body as it is built, and stop the table at a bound below
   65,536 characters, naming the rest.
2. Catch the failure of one batch's sync, collect it, and exit nonzero at
   the end.
3. A dry run with `-MaxFindingsPerIssue 1000` and a policy that keeps
   every rule whole, and a body cut short (a test value of the bound), in
   the completion notes.

## Acceptance criteria

- [x] No issue body the script writes is over 65,536 characters,
      whatever the batch's size; a cut table names how many findings it
      leaves out and links them.
- [x] A part's left-out findings can be told from its own body, apart
      from its siblings' (a dry run on a file cut by line).
- [x] A cut hotspot batch links SonarCloud's hotspot list, not
      `/project/issues`.
- [x] A batch whose sync fails is reported, the others sync, and the run
      exits nonzero.
- [x] `tools/sonar-triage/README.md` says both.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- A dry run with a bound small enough to cut a body (in the completion
  notes; no test harness for the script exists).

## Completion notes

What was done:

- `Format-IssueBody` builds the findings' table through `Format-FindingTable`,
  which measures the body in UTF-8 bytes (never fewer than GitHub's
  characters) against a new `-MaxBodyLength` (60,000 by default, 4096 to
  65536). Past it the table keeps as many rows as fit, then says how many it
  left out, links a SonarCloud list holding the batch's findings, and names
  each left out as ``- `path:line` ``. If those lines don't fit either, the
  body names the first and last left out and how many lie between, with the
  same link. The link (`Get-CutLink`) is the rule's list for a rule batch,
  `files=` plus `rules=` for a file or long-tail batch, and
  `/project/security_hotspots?files=` for hotspots; each is checked with
  `/api/issues/search` or `/api/hotspots/search` (it must return every
  finding's key) before it is used, and the project's whole list stands in,
  with a warning, when none checks out.
- A parent's table of parts is cut the same way, with a count of the parts
  left out (GitHub lists them all as sub-issues). Deviation: the ticket named
  only the findings' table, but the criterion says no body the script writes
  passes the limit, and a parent of many parts did.
- `Sync-BatchIssue` refuses a body over the bound (a guard should the cut
  ever miss), and `Sync-GitHubIssue` catches each batch's create or edit,
  each link and each close: the failure is printed with the batch key and
  the error, the rest goes on, a part whose parent failed isn't linked, and
  the run exits 1 after listing the failures. The summary line counts them.
- Two additions for the dry runs, both in the README: `-BodyDirectory` writes
  each body to a file, and dot-sourcing the script defines its functions
  without running it, so a harness can feed it findings.
- A batch under the bound gets the very body it got before: the old and new
  scripts' bodies for the live backlog are byte-for-byte the same.

Dry runs (synthetic findings fed to `Invoke-Triage` through a dot-sourced
harness; the live backlog holds 4 findings; `gh` faked for the `-Apply` one):

- `-MaxFindingsPerIssue 1000` and a policy keeping every rule whole: a rule
  batch of 1,000 long findings, body 59,941 bytes, 84 rows and 916 short
  lines; one of 400, body 59,769 bytes, 134 rows and 266 short lines.
- `-MaxBodyLength 4096`, a whole rule of 150 findings and 120 hotspots:
  bodies of 4,079 and 3,745 bytes, each naming first and last left out and
  how many between; the hotspot batch links
  `/project/security_hotspots?id=…`, the rule batch `/project/issues?…`.
- A file of 60 findings cut by line into three parts (default cap,
  `-MaxBodyLength 4096`): each part lists its 5 rows and then its own 15
  left out by line (part 2: `big.rs:275` to `big.rs:373`), apart from its
  siblings'.
- `-MaxFindingsPerIssue 1` with 1,500 findings: the parent's body is 59,913
  bytes, 783 parts listed and 717 counted.
- The links checked live, on the 4 real findings with the table cut to
  nothing: the long-tail batch's `files=…&rules=…` and a rule's `rules=…`
  list both returned every key and were used. The hotspot search accepted
  `files=` (no hotspot is open, so no positive check was possible).
  Synthetic findings' keys aren't in SonarCloud, so their links fell back to
  the project's whole list, with the warning.
- `-Apply`, with the create of one part refused (HTTP 422): the 4 other
  batches were created, the 2 other parts linked, the failure listed, exit 1.
- Windows PowerShell 5.1 runs the file cut by line and the live dry run.

From the review (CodeRabbit): a link's check pages through the search
and needs every key, never a total alone; `-BodyDirectory` names carry a
hash of the key, so two keys that read alike don't overwrite each other;
a stale issue that may hold a finding of a batch that failed to sync (by
its rule, file or area) stays open, not closed as regrouped or fixed; body
file names are ASCII and under 255 bytes; paths too long to name even the
first and last left out leave the count and the link alone; and a link
check that got one item back no longer throws
(the `-Apply` dry run again, with an open part of a refused batch: kept,
and an unrelated stale issue closed).

Follow-ups: none
