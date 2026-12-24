---
id: "3883"
title: "A key written twice in shuyi.ron or a template's answers is an error, as in a game's data files"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3883 — A key written twice in shuyi.ron or a template's answers is an error

## Context

Found while working 3857, which made a key written twice in a map of a
RON data file an error at its second place (`SH2009`). It covers what
reads through `shuyi_assets::ron`. The tools read the files a person
writes for them with `ron` itself, so there the last of two equal keys
still wins without a word:

- `shuyi.ron` (`Config::parse`, `crates/cli/src/project.rs`): `editions`,
  `shots`, `targets`, `icon_sizes`, `wide_set_glyphs` and the export
  part's `targets`. Two `"web"` entries of `targets` lose the first one's
  settings;
- `answers.ron` for `shuyi new --answers` (`Answers::parse`,
  `crates/cli/src/template.rs`);
- a template's `template.ron` (`Template::read`, the same file):
  `short_names`.

## Nick input

None.

## Scope

**In:**
- The three readers go through `shuyi_assets::ron` (`parse_ron`, or
  `parse_ron_implicit_some` for `shuyi.ron`), so a repeated key is an
  error that names the key and both lines. Their messages keep the file
  they name today, and a syntax error its line and column.

**Out (do not do):**
- Files the tools write themselves (a tick record, a ledger, a reveal
  kit's manifest, `made.ron`).
- Saves and settings of a player (`shuyi-ui`, `shuyi-platform`).

## Implementation steps

1. Move the three readers, and see which tests pin their messages.
2. Add a repeated-key test for each.

## Acceptance criteria

- [ ] **Guard:** a test for each of the three files writes a key twice in
      every map it holds and expects an error with the second key's line.
- [ ] `shuyi check` on a game whose `shuyi.ron` lists a target twice
      fails, naming the target and its line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each reader refuses a key written twice, and still reads every
  `shuyi.ron` and `template.ron` of this repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
