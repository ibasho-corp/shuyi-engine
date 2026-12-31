---
id: "4745"
title: "A web game whose start throws once its pack arrives shows the error, not Loading for good"
type: bug
milestone: After MVP
tier: 3
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4745 — A web game whose start throws once its pack arrives shows the error, not Loading for good

## Context

Found by 3387 (2026-12-30), which fixed the same fault in
`crates/cli/web/storage.js`. Read in the code, not seen in a browser.

`shell.js` shows an error it hears as the page's `error` event or in
`console.error`. An error thrown inside a promise is neither. In
`crates/cli/web/pack-file.js`, `shuyi_fetch_pack` calls the game's start from
its fetch's promise, two ways:

- from `arrive`, once the pack's index is in: a throw becomes the fetch's
  `problem`, which only the game reads, and the game never started;
- from the last `.then(begin)`: a throw is an unhandled rejection.

Either way the page stays on "Loading". The start is the bundle's `load`,
which calls every plugin's `register_plugin` before its first promise, so a
plugin that throws there does this. It needs `shuyi_storage_ready` to have
its reads by then, so that it calls the start at once.

## Nick input

None.

## Scope

**In:**
- An error the start throws reaches `console.error` as the error itself,
  both ways, and isn't taken for a broken pack. The pack's stream goes on.
- The other promises of `crates/cli/web/*.js` that are our own are looked
  over for a last handler that can throw.

**Out (do not do):**
- `mq_js_bundle.js`, which isn't ours.
- Showing every unhandled rejection of a page.

## Implementation steps

1. Add cases for `pack-file.js` to `tools/web-check/js-tests/index.html`, with
   a stubbed `fetch` and a start that throws; see them fail.
2. Catch the start's error in `begin` and give it to `console.error`, as the
   end of `read_estimate` in `storage.js` does.
3. Look over the other plugins.

## Acceptance criteria

- [ ] A start that throws as the index arrives is told, and `problem` stays empty.
- [ ] A start that throws after the fetch failed is told.
- [ ] The completion notes list the promises looked over.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Browser: the two cases above, in `tools/web-check/js-tests`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
