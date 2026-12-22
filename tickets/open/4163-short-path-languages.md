---
id: "4163"
title: "A game on the short path gains a language by adding a folder"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4163 — A short-path game gains a language by adding a folder

## Context

Found by the audit of 2026-12-21. The engine reads language packs
(`lang/<tag>/lang.ron` and `ui.ron`, `docs/formats.md`), lets the player
pick one (`OptionRow::language()`) and starts in the system's language. A
game made with `shuyi new` can use none of it:

- `BasicData` (`crates/ui/src/basic.rs`) builds
  `Lang::new(english, BTreeMap::new())` at load and at reload. The empty
  map is the packs. `BasicGame` has no method for a language.
- No example loads a pack. hello-grid gives an empty map too
  (`examples/hello-grid/src/loading.rs`, `Lang::with_source`).
- No page and no skill shows how. The functions that read a pack
  (`crates/assets/src/lang.rs`, `from_files`, `from_files_in`) want
  `PackRules`, whose `new` takes limits for dialogue lines and the list of
  dialogue tokens. A small game has neither.

Visions of Shuyi wrote a 257-line loader of its own. 2352 (the engine's
own words in other languages) and 2353 (a debug language) don't cover
this.

## Nick input

None.

## Scope

**In:**
- One function in `shuyi_assets::lang` that reads a game's English and
  every pack under `lang/` from a bundle folder. The dialogue limits and
  tokens are optional.
- `BasicData` uses it at load and at reload, so a pack in `files/lang/`
  just works and changes under `--watch`. A game with only `en.ron` works
  as today, byte for byte in its view.
- `BasicGame` can say which language the game is written in. English is
  the default.
- `cargo shuyi check` and `lang-status` read the same packs the game does.
- The book has a short "Add a language" section, on the example the test
  uses. The skill that covers text points at it.
- **Either order with 2351:** if 2351 is done, the engine's English lies
  beneath the game's in the new function too. If not, 2351 adds it in
  this one function, not in each `Lang::new`.
- **Either order with 2353:** if 2353 is done, the debug language is made
  from what this function reads. If not, 2353 adds it there.
- **Either order with 4162:** if 4162 is done, take languages off the
  book's list of what a game outgrows the short path for. If not, 4162
  leaves that line to this ticket.

**Out (do not do):**
- Translating the engine's own words: 2352.
- Changing Visions' loader, or the pack format.
- Fonts for another script: 4162 gives the font table.

**Estimated size:** about 600 lines (code 200, tests 250, docs 150).

## Implementation steps

1. The function, with a pack that is broken, partly translated or of an
   unknown tag each giving the problems `from_files` gives today.
2. `BasicData`'s load and reload, and `BasicGame`'s method.
3. The test on a new template game, then the book and the skill.

## Acceptance criteria

- [ ] A test makes a game from the template and adds `lang/ja/` with its
      `lang.ron` and `ui.ron`. With no Rust changed, the title shows in
      Japanese when the system's language is Japanese.
- [ ] In the same game, `OptionRow::language()` lists both languages and
      the pick is there at the next start.
- [ ] `cargo shuyi check` fails on a broken pack with its file and line,
      and `lang-status` counts what is not translated.
- [ ] Changing `ui.ron` under `--watch` changes the text on screen.
- [ ] A game with no `lang/` folder has the same frames as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the function with no pack, one, two, and a broken one, and with
  and without dialogue limits.
- Integration: the template game above, headless.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*
