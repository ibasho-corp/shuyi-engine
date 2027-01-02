---
id: "4827"
title: "The template, the tutorial and the examples drop a web.title that copies app.name"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3354"]
nick_input: none
completed:
---

# 4827 — The template, the tutorial and the examples drop a web.title that copies app.name

## Context

From 3354: the web page takes `app.name` when `shuyi.ron` has no
`web.title`. The new game's `templates/shuyi-default/base/shuyi.ron`,
the `shuyi.ron` of each step under `site/tutorial/` and of
`examples/snake` and `examples/trails` still write the name twice. A
game whose name changes (a remix, 3496) keeps the old title in its tab.

## Nick input

None.

## Scope

**In:**
- Remove `web.title` from each of those files where it equals
  `app.name`; keep it where it differs or there is no `app`.
- Bless `crates/cli/src/template/plans.golden`, and fix any test or
  tutorial page that reads the line.

**Out (do not do):**
- Removing `web.title` from the schema.

## Implementation steps

1. `grep -rn 'title:' templates site/tutorial examples/*/shuyi.ron`, and
   edit the files the Scope names.
2. Run `cargo test -p shuyi-cli` and bless what changed.

## Acceptance criteria

- [ ] A game made by `shuyi new` has no `web.title`, and its web page's
      title is `app.name`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed template, or the completion notes have a `Skills:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Snapshot: `plans.golden` without the line.

## Completion notes

*(Filled in by the session that completes the ticket.)*
