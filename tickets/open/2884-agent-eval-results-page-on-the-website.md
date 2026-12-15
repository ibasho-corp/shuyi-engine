---
id: "2884"
title: "The agent eval's results on the website: each task's pass rate, minutes, cost and lines per release, read from the eval-results branch"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2525"]
nick_input: none
completed:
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

## Scope

**In:**
- `pages.yml` copies `summary.json` (and `results.json`, if the page
  links it) from `eval-results` into the site's data before `zola
  build` (`git fetch origin eval-results`; nothing, and the page says
  "no runs yet", while the branch doesn't exist).
- A page under `site/content/` (a section of its own, or `learn/`'s, as
  the docs map says) that reads it: per task, the latest runs' pass rate,
  median minutes (cargo's and the agent's), cost and lines added, the
  agent's version and the model, each release's runs together; a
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

- [ ] The site builds with and without the `eval-results` branch.
- [ ] The page shows each task's pass rate, minutes, cost and lines by
      run, the agent and the model, and marks a single graded run
      indicative.
- [ ] Nothing of a transcript or a report is read or shown.
- [ ] `gates --fast` passes, and the site's own checks.

## Tests required

- The site's build on a made-up `summary.json` (the `site/tests` way).

## Completion notes

*(Filled in by the session that completes the ticket.)*
