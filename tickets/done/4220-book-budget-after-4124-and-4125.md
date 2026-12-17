---
id: "4220"
title: "The book's word budget holds the pages 4124 and 4125 changed"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4220 — The book's word budget holds the pages 4124 and 4125 changed

## Context

`main` (at `3c026f530`) fails CI's `site` job and `xtask`'s
`book::tests::the_book_s_pages_pass` (in `sound-give-up` and
`test (windows-latest, 2/2)`), with:

```text
site/content/learn/book/actions.md: 2483 words, over its cap of 2300
site/content/learn/book/box-pusher/05-undo.md: 797 words, 10 % or more under its cap of 900: lower it to 800
site/content/learn/book/box-pusher/07-save.md: 784 words, 10 % or more under its cap of 900: lower it to 800
```

Ticket 2890 (#1022) added `tools/book-budget.ron`, its caps counted on its
own base. 4124 (#1020) and 4125 (#1025) changed those pages and were merged
first: `actions.md` gained `action_set!`, and steps 05 and 07 got shorter.
Each PR passed on its own base: a merge race, which `main`'s ruleset
doesn't stop before the merge
([D-2026-11-28.46](../../docs/decisions.md#2026-11-28-no-up-to-date-branch-rule-for-main):
no up-to-date branch rule, no merge queue).

## Nick input

None.

## Scope

**In:**
- `actions.md`'s cap raised to 2,500, with a `//` comment saying why its
  words stay on that page.
- `box-pusher/05-undo.md`'s and `box-pusher/07-save.md`'s caps lowered to
  800, as the check names.

**Out (do not do):**
- Any change to the pages or to `crates/xtask/src/book/`.

## Implementation steps

1. Raise `actions.md`'s row, with its comment; lower the two steps' rows.

## Acceptance criteria

- [x] `cargo xtask check-book` passes.
- [x] `cargo test -p xtask --bins -- book::tests` passes.
- [x] The completion notes have a `Guard:` line.
- [x] `gates --fast` passes locally.

## Tests required

- Unit: the existing `book::tests::the_book_s_pages_pass`.

## Completion notes

- `actions.md`'s cap is 2,500 (2,483 words). Its 183 words over are 4124's
  `action_set!`: the short path to a game's own actions, written beside the
  `ActionSet` it writes and the long form it stands for. Moving it to
  another page would split one topic in two, so the row's comment says why
  it was raised instead.
- Steps 05 and 07 are held to 800 (797 and 784 words), keeping what 4125
  and 4124 saved.
- Book: none, no page changed.
- Skills: none, no schema, template, format or problem code changed.
- No break.

Guard: none, a page PR and a budget PR each pass on their own bases, and `main`'s ruleset holds no up-to-date branch rule (D-2026-11-28.46), so no PR-time check sees the pair; on `main` the budget check (`cargo xtask check-book`, `book::tests::the_book_s_pages_pass`) fails it, and open ticket 3580 is to make that red `main` open an issue.

Follow-ups: none
