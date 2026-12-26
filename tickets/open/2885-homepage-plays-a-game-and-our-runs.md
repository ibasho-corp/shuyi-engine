---
id: "2885"
title: "The homepage plays a game, and a page of our own agent runs gives each run's brief, model, hours and misses"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4005", "2525"]
nick_input: sign-off
completed:
---

# 2885 — The homepage plays a game, and our runs

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

`site/templates/index.html` has no picture and no game, and
`site/content/_index.md` says "one example" when there are three
(hello-grid, snake, trails). The Reddit post that started the sprint
persuades because it shows a game. 2843 covers only the README.

This page lists **our own** runs. It takes no submissions and hosts
nobody's game: D-2026-11-28.31 says Shuyi offers no hosting or gallery
for users. The public launch's wording still waits on 2859.

## Nick input

**Sign-off:** a run goes on the page only when Nick says it is good enough to show (decision of 2026-12-14: results stay private unless they are). The repository is public, so a run is never put in a PR before Nick says yes. He plays the run's game and reads its page in a local build (`zola serve` on his machine, from the run's private output), and says yes or no in the session; only then does a PR add the page.

## Scope

**In:**
- The index hero plays a web build through the playground runner
  (2814), with the example's `preview.png` as its fallback.
  - **Either order with 2897:** if 2897 is done, the playing game takes
    the place of its still picture, which stays as the fallback; if not,
    nothing to do (2897 leaves a hero that is already there alone).
- A strip of `examples/*/preview.png`.
- `site/content/runs/`, written by an xtask from a run's results (2525,
  4005): the frame, the web build, the brief verbatim, the model, the
  minutes, the tokens, the failed attempts, and whether anything was
  edited by hand (never, for a listed run).
- The copy fixed ("one example").

**Out (do not do):**
- Launch posts and listings (2859–2865). Store pages (3493).
- Any run Nick hasn't signed off.

## Implementation steps

1. Add the hero partial and the runs section in `site/templates`.
2. Write the xtask that writes a run's page from its results.
3. Add a site test that every example has a preview and a page.

## Acceptance criteria

- [ ] The homepage plays a web build in the page and falls back to a picture.
- [ ] A run's page states its score and its misses.
- [ ] The website gate passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

The website gate; the xtask's unit tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
