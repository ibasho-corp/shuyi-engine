---
id: "2897"
title: "The home page opens on a game, a shared link shows a picture, and its cards and search tell the truth"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2897 — The home page opens on a game and tells the truth

## Context

The audit of 2026-12-21 read the live site as a newcomer would. Four
things are wrong, and none needs the release:

1. **No game to see.** `https://shuyi.dev/` is 11,932 bytes with no
   `img`, `video`, `canvas` or `iframe`. `site/copy-previews.sh` already
   puts each example's animated `preview.png` at `/previews/<name>.png`,
   and only the Examples page shows them. 2885 plans a hero that plays a
   game, but it waits for more work.
2. **A shared link has no picture.** No page has an `og:` or `twitter:`
   tag (`site/templates/base.html`), so a link posted in a chat or on a
   forum shows bare text.
3. **Two cards are wrong** (`site/data/features.toml`):
   - "Hot reload of code" shows **Ready**. It names only 2905, a research
     ticket that is done. The work is 3724, 3725 and 3726, all open.
     `status` in `crates/xtask/src/site_data.rs` counts any done ticket
     as built.
   - "Sound" says groups with ducking are "to come". 2341 to 2345, 2394
     and 3029 are all done. Positional sound (2363, parked) is still to
     come.
4. **The search says nothing matches in the middle of a word.** Zola's
   index holds word stems, so "localization" is stored as "local".
   `find` in `site/static/search.js` looks for index words that start with
   what was typed. "localiz" is longer than "local", so the list is empty
   until the word is finished (read in the code, not run).

## Nick input

None. One optional click for Nick, after this lands: the repository's
Settings, *Social preview*, upload the same picture.

## Scope

**In:**
- **The first screen shows a game:** one example's animated preview, with
  alt text that says what happens in it, linked to the page that plays it.
  Pick the example with the best picture on the day. A person who asked
  their system for less motion gets a still frame (a `picture` element,
  since CSS can't stop an animated PNG).
  - **Either order with 2885:** if 2885 is done, its playing game is there
    already, so leave the hero as it is; if not, add the picture (2885
    then puts the playing game in its place and keeps the picture as the
    fallback).
  - **Either order with 3615:** if 3615 is done, the picture is Snake's;
    if not, pick another (3615 changes it).
- **Every page has `og:title`, `og:description`, `og:image`, `og:url` and
  `twitter:card`.** The picture is 1200 × 630, made by a script from an
  example's `frame-png` shot at build time, like the previews. Addresses
  come from the base URL, since no source file may name the site's host.
  `site/check-build.sh` fails when a built page lacks one of the tags or
  names a picture that isn't in the build.
- **The cards.** "Hot reload of code" names 3724, 3725 and 3726, and its
  text says that they are planned. The Sound card's text says what works
  today and names positional sound as to come.
- **The class:** `cargo xtask site-data` fails a card whose only done
  tickets are of type `research` or `decision`, naming the card and the
  ticket. This is the guard, inside a command that already runs.
- **The search** finds a page while the last word is half typed. For the
  last word, match pages whose own words start with what was typed, not
  only stems. Every earlier word matches as today.

**Out (do not do):**
- The favicon (2874), the number of examples and the new cards (2887).
- The playing hero, the strip of previews and the runs (2885).
- Tags for one page alone, or a picture made for each page.
- Any request to another host.

**Estimated size:** about 420 lines (templates and scripts about 190, code about 90, tests about 110, docs about 30).

## Implementation steps

1. The two cards and the `site-data` check, tests first.
2. The search, with `site/tests/search.mjs` typing words letter by letter.
3. The tags, the picture's script and `check-build.sh`'s check.
4. The hero. Look at it on a phone's width and with less motion.

## Acceptance criteria

- [ ] The built home page's first screen has an example's preview with
      alt text, linked to playing it.
- [ ] Every built page has the five tags, and the picture is 1200 × 630.
      `site/check-build.sh` fails a page without them.
- [ ] No card shows **Ready** for a feature whose build tickets are open.
      `cargo xtask site-data` fails a card that rests on research alone.
- [ ] `tests/search.mjs` types "localization", "rebinding" and
      "playground" letter by letter from the third letter, and fails on an
      empty list.
- [ ] The completion notes have a `Guard:` line naming the two checks and
      the search test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `site_data` with a card on a done research ticket, on a done
  feature ticket, and on one of each.
- Property: none.
- Snapshot / integration: `site/tests/search.mjs` and
  `site/check-build.sh` over a built site.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
