---
id: "2884"
title: "The agent eval's results on the website: each task's pass rate, minutes, cost and lines per release, read from the eval-results branch"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2525"]
nick_input: none
completed: 2026-12-15
---

# 2884 — The agent eval's results on the website

## Context

2525 runs Claude Code on each ready task of the eval in CI, by hand and
before each release (the MVP, a minor or a major), and keeps the numbers on the data branch `eval-results`: `results.json`
(one entry a run) and `summary.json` (per task, agent and ISO week: the
runs, the passes, the pass rate and the medians of minutes, cargo
minutes, tokens, cost and lines added). Nick decided on 2026-12-14 that
the numbers go on the website, and the transcripts never do
([`docs/decisions.md`](../../docs/decisions.md), *the agent eval runs Claude
Code on Nick's subscription, by hand and before each release, and its
numbers go on the site*,
`D-2026-12-14.12`). No engine publishes how well an agent makes a game with
it (2525's context); this is the page that shows it.

## Nick input

None.

## Open questions

- Q1 [fact] Does `summary.json` name the agent's version, the model and
  the engine's commit the page must show? | default: no, only
  `results.json`'s runs do | settled by doc: `crates/xtask/src/eval/record.rs:91`
  (the summary had task, agent and week, no version, model or commit)
- Q2 [technical] (needs Q1) Where does the page read them from? |
  default: the summary gains `engines`, `agent_versions` and `models` per
  entry, so the site copies the summary alone and never `results.json`
  (whose records hold more than the page shows) | settled by agent: this
  ticket's **In**, `record.rs`'s `summary`
- Q3 [technical] What is "a release's runs together"? | default: a week
  of the summary, as a release's runs (three a task) are made together,
  with the engine's commit(s) it ran at named over its table | settled
  by agent: this ticket's **In**, `site/templates/agent-eval.html`
- Q4 [technical] Where does the page live, and what links it? | default:
  its own page, `/agent-eval/`, linked from Examples' introduction (the
  docs map's site row names no place) | settled by agent: this ticket's
  **In**

## Scope

**In:**
- `pages.yml` copies `summary.json` (never `results.json`) from
  `eval-results` into the site's data before `zola build`
  (`site/fetch-eval.sh`; nothing, and the page says "no runs yet", while
  the branch doesn't exist).
- `eval-record`'s summary names, per entry, the engine commits, agent
  versions and models its runs name (`engines`, `agent_versions`,
  `models`), for the page to show (Q2).
- A page under `site/content/` (a section of its own, or `learn/`'s, as
  the docs map says) that reads it: per task, the latest runs' pass rate,
  median minutes (cargo's and the agent's), cost and lines added, the
  agent's version and the model, each release's runs together (a week
  of the summary a table, newest first, the engine's commit over it); a
  week with one graded run marked
  indicative; a line on what the numbers are (Claude Code's own cost
  estimate on a subscription, k runs at each release) linking `evals/README.md`.
- A link to it from the home page or the examples page, where the docs
  map puts such a link.

**Out (do not do):**
- Transcripts, `PROBLEMS.md` or `NOTES.md` text: never published.
- Changing what the runs measure (2525) or adding agents (3986).
- A gate on these numbers (2525's **Out**).

**Estimated size:** about 200 lines.

## Implementation steps

1. Read 2525's `evals/README.md` *The scheduled runs* and the shape of
   `summary.json` (`crates/xtask/src/eval/record.rs`).
2. Add the copy to `pages.yml`, and the page's template and content.
3. Check it on a made-up `summary.json` with `zola build` locally.

## Acceptance criteria

- [x] The site builds with and without the `eval-results` branch.
- [x] The page shows each task's pass rate, minutes, cost and lines by
      run, the agent and the model, and marks a single graded run
      indicative.
- [x] Nothing of a transcript or a report is read or shown.
- [x] `gates --fast` passes, and the site's own checks.

## Tests required

- The site's build on a made-up `summary.json` (the `site/tests` way).

## Completion notes

- `site/fetch-eval.sh` copies `summary.json` from `eval-results` to
  `site/data/eval-summary.json` (git-ignored); `pages.yml` runs it before
  `zola build`. A missing branch (`git ls-remote --exit-code` answers 2)
  copies nothing; any other failure fails the build. `fetch-eval.sh FILE`
  copies a summary of one's own.
- `site/content/agent-eval.md` and `templates/agent-eval.html`: what the
  numbers are, linking `evals/README.md`, then a table a week, newest
  first: per task and agent, the agent's version, the model, passes of
  graded runs with the rate, `indicative: one graded run`, lost and
  withheld counts, and the median minutes, cargo minutes, cost and lines
  added; the engine's commit(s) over each table. Examples' introduction
  links it.
- `site/check-build.sh` builds the page without a summary (it says no
  runs yet) and with `site/tests/eval-summary.json`, a made-up one, and
  checks each shown value.
- Deviation: `crates/xtask/src/eval/record.rs`'s summary gains
  `engines`, `agent_versions` and `models` per entry (Q2), so the page
  reads only the summary; what the runs measure is unchanged. Its test
  checks them. The summary on `eval-results` gets them at the next
  recorded run; until then the page shows those cells empty.
- Docs: `site/README.md` (*What is where*), `evals/README.md` (*The
  scheduled runs*), `docs/README.md`'s eval row.

Follow-ups: none
Coordinated: 3502 (both edit site/README.md, in different places; git merges both)
Coordinated: told 4007, 3799, 3376, 3975, 3949, 4006, 2339, 3942, 4002, 3980; no overlap
No break: xtask is no published crate, and the summary only gains fields.
Book: none, no public API changed
