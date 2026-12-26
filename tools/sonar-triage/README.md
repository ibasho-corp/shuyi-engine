# sonar-triage

Turns SonarQube Cloud's *overall* issue backlog into batched GitHub issues.

The SonarCloud scan in `ci.yml` grades only new code, so nothing looks at what
was already on `main`. This script does: it reads the SonarCloud API, drops
findings that `policy.jsonc` accepts or defers, groups the rest into batches,
and keeps one GitHub issue per batch, labelled `sonar`, that a fix session can
pick up whole.

Copied from the game repository, which keeps its own copy (ticket 2007).
[ADR-0017](../../docs/adr/0017-sonar-backlog-becomes-batched-github-issues.md)
adopts the game's design, and
[game ADR-0071](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/docs/adr/0071-sonar-backlog-becomes-batched-github-issues.md)
holds it with the alternatives it rejected. The skills that use it:
`sonar-triage` (refresh the queue) and `sonar-fix` (fix one issue).

## Running it

```powershell
# Dry run. Reads only; prints the batches and what it would create, edit or close.
./tools/sonar-triage/sonar-triage.ps1

# Sync GitHub issues for real.
./tools/sonar-triage/sonar-triage.ps1 -Apply
```

Reads are anonymous (the project is public), so a dry run needs no secret.
`gh` must be signed in for anything that touches GitHub (a dry run lists the
open `sonar` issues too). Runs on Windows PowerShell 5.1 and on `pwsh` 7; CI
uses the latter.

| Flag | Default | Effect |
|---|---|---|
| `-Apply` | off | Create, edit and close GitHub issues. Without it nothing is written. |
| `-PushResolutions` | off | Also mark policy-accepted findings Won't Fix in SonarCloud. Needs `SONAR_TOKEN` with issue-admin rights and asks first, because it changes shared state. |
| `-RuleBatchMinFiles` | 3 | A rule found in at least this many files becomes one rule-wide batch. |
| `-FileBatchMin` | 2 | A file left with fewer findings than this rolls into its area's long-tail batch. |
| `-MaxFindingsPerIssue` | 25 | No issue lists more findings than this; a bigger batch splits into a parent and sub-issues (below). |
| `-MaxBodyLength` | 60000 | No issue body is longer than this, in UTF-8 bytes (GitHub refuses one past 65,536 characters); a longer table is cut (below). 4096 to 65536; lower it only to try a cut. |
| `-BodyDirectory` | none | Also writes each issue's body to a file in this folder, to read what a dry run would write. |
| `-PolicyPath` | `policy.jsonc` beside the script | For trying a policy change without editing the real file. |
| `-ProjectKey`, `-Organization`, `-HostUrl`, `-Label` | this repo's values | |

`.github/workflows/sonar-triage.yml` runs it every Monday at 06:00 UTC with
`-Apply`, and from the Actions tab. A run from the Actions tab is a **dry run**
unless `dry_run` is unticked.

## How findings are batched

1. A rule found in **`-RuleBatchMinFiles` or more files** becomes one
   rule-wide batch. One rule is one decision, so it is one PR.
2. Everything left groups **per file**.
3. A file left with fewer than `-FileBatchMin` findings rolls into a
   **long-tail** batch for its top-level folder (`crates`, `examples`), so
   the queue doesn't fill with one-finding issues.
4. A batch over **`-MaxFindingsPerIssue`** findings splits. Its own issue
   becomes a **parent** holding the rule-wide decision and a table of parts;
   each part, at most the cap, is its own issue, linked as a GitHub
   **sub-issue** of the parent. Parts follow the directory tree (crate, then
   folder, then file), small neighbours are packed back together in path
   order, and a single file over the cap is cut by line, so fixing one part
   leaves the others alone. A part's marker key is
   `<parent key>@<first path>[#<chunk>]`.
5. A rule whose `policy.jsonc` entry says **`"split": false`** (with a
   `reason`) keeps its rule-wide batch whole, past the cap: for a fix of
   one token or one line per finding, parts only make more PRs (ticket
   3554). Such a rule is a rule-wide batch in however few files. A
   `split` that isn't `true` or `false`, or `false` without a `reason`,
   is an error. An entry with `split` and no `verdict` decides no
   verdict: the other entries for the rule still apply, in any order.
   When a rule is kept whole, its open parts close with a comment that
   they were regrouped into the rule's issue, not fixed.

Each issue body opens with `<!-- sonar-triage:v1 key=... -->`. That marker is
the only state the script keeps: it re-reads open `sonar` issues, matches
markers, and creates, edits or closes to match. Re-running is idempotent;
labels added by hand stay, and a title edited by hand is put back. A settled
`-Apply` reports `created 0 / edited 0 / linked 0 / closed 0`.

A `@word` in a Sonar message is put in backticks, so an issue never mentions a
GitHub user (`AGENTS.md` rule 11).

## Long batches and failed syncs

A batch kept whole can list more findings than GitHub takes in one issue
body (ticket 3586). Past `-MaxBodyLength`, the findings' table lists as many
rows as fit, then says how many it left out, links a SonarCloud list that
holds them, and names each one left out by file and line, one short line
each: a part cut by line shares its file and rules with its siblings, so no
link alone tells its findings from theirs. If even those lines don't fit,
the body names the first and last left out and how many lie between. The
link is the rule's list for a rule batch, a list filtered by `files=` and
`rules=` for a file or long-tail batch, and the hotspot list filtered by
file for security hotspots (their `securityhotspot:<category>` keys are this
script's labels, not SonarCloud rules). Each is checked against SonarCloud's
API before it is used; one that doesn't list every finding gives way to the
project's whole list, with a warning. A parent's table of parts is cut the
same way, with a count of the parts left out: GitHub lists every part above
the body as a sub-issue. A dry run prints each cut body's size and what it
left out.

A create, edit, link or close that GitHub refuses is reported, with its
batch key and the error, and the run goes on with the rest. The run then
exits 1, so the weekly workflow shows the failure.

## Saying a finding is wrong

Edit `policy.jsonc`; don't change the code to dodge it and don't add
`// NOSONAR` or `#[allow]`:

```jsonc
{
  "rule": "rust:S3776",
  "verdict": "accept",
  "paths": ["crates/core/src/turn.rs"],
  "reason": "Why this rule is wrong *here*, citing an ADR or a ticket."
}
```

`verdict` is `fix` (the default), `accept` or `defer`. `accept` and `defer`
**require** a `reason`; the script refuses to run otherwise. Suppressed counts
are printed by rule on every run, so nothing disappears silently.

## Known limits

- `/api/rules/show` returns a rule's name but an empty description on this
  plan, so issue bodies link to the rule's SonarCloud page rather than quoting
  it.
- Sonar issue keys change on re-analysis, so batches are keyed by rule or
  path, and a fix session re-checks every finding against `HEAD`.
- The API refuses paging past 10,000 issues; the script stops there.
