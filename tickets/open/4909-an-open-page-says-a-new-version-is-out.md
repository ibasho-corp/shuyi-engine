---
id: "4909"
title: "An open web page says when a new version is out, and reloads without losing the save"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4909 — An open web page says when a new version is out, and reloads without losing the save

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

In the video a new version went out about every ten minutes, and players
were told to refresh [51:13] (`docs/research/first-hour.md`). His most
polished game looks for a new version once a minute by itself. Our web page
never learns that its files changed. This comes after 3357, which makes the
page that stays.

## Nick input

`None.`

## Scope

**In:**
- A small file with the build's name beside the page, a quiet look at it, and
  a button, "New version. Reload".

**Out (do not do):**
- Reloading by itself during a run, which would end it.
- Keeping the run itself across a reload (3724, 3725).

**Estimated size:** about 300 lines (code 120, tests 130, docs 50).

## Implementation steps

1. `crates/cli/src/web.rs`: `fill` writes `build.txt` with the 12 characters of `build_name`, and `current_files` lists it.
2. `crates/cli/web/shell.js`: fetch `build.txt`, uncached, when the tab is shown again and once a minute. A failed fetch is silent and tried again.
3. `crates/cli/web/index.html`: the button, shown when the names differ. Its words come from the game's language file, with English as the fallback.
4. On a click, reload. On the title screen, where there is no run to lose, the page reloads by itself, once. Leaving the page already makes the game save (`lifecycle.js`).
5. 2790's line for a refused old build points at this button.

## Acceptance criteria

- [ ] A page left open shows the button within 60 s of a new build, and never before.
- [ ] After the click, the save made before it is there.
- [ ] A host without `build.txt` gives no error and no button.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `build.txt` equals the `?v=` in `index.html`.
- Browser (`tools/web-check`): save, swap the build, press the button, read the save. It runs in CI's `web-render` job.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
