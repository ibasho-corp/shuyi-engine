---
id: "3936"
title: "Each of shuyi-ui's argued exhaustive types says why it can't grow"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3933"]
nick_input: none
completed:
---

# 3936 — Each of shuyi-ui's argued exhaustive types says why it can't grow

## Context

[ADR-0195](../../docs/adr/0195-every-exhaustive-type-moved-or-argued-before-release.md)
§1: an exhaustive public type stays exhaustive only when it is argued,
`plain`, `closed` or `private` in `tools/exhaustive.ron`, with a `//`
comment above it saying why it can't grow. 3933 made `cargo xtask api`
fail an argued path with no comment, and put the paths argued before
ADR-0195 under a comment `// Not argued yet (ADR-0209): 3936 …`, a group
that only shrinks (ADR-0209). This ticket empties `shuyi-ui`'s: 212
paths, 138 type names, when 3933 merged.

The rule of a comment's reach (ADR-0209, the file's header): a block of
`//` lines covers every path after it up to the next comment, a blank
line or the list's `]`. So one reason may head several lines of like
types, and a type's re-export paths share it.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None. Arguing or moving a type is technical (ADR-0195).

## Scope

**In:**

- Each `shuyi-ui` path under the marker: read the type, then either
  - **argue it**: a `//` comment above its group, in words a reader can
    check against the code (ADR-0039's kinds: its fields are its whole
    meaning, the set is closed, a private field means no game builds it),
    regrouping lines so each reason covers only the types it is true of;
    or
  - **move it**, when no such reason is true: `#[non_exhaustive]` with a
    constructor (ADR-0039, ADR-0151), out of the file, with a `Breaking:`
    line and a `migration` block, as 3904's steps 3 to 5 say.
- At the end `shuyi-ui`'s lists hold no `// Not argued yet` comment.

**Out (do not do):**

- Other crates' markers: 3934 (`shuyi-core`), 3935 (`shuyi-assets`), 3937
  (`shuyi-cli`), 3938 (the small crates, and the marker's removal).
- `shuyi-ui`'s `open` types: none are left (3901).

**Estimated size:** about 800 lines (data 700, code 60, tests 40), counted
from the steps and doubled, if no type moves; each moved type adds its
constructor, its test and its literals' fixes.

**Split:** past 1,000 lines, finish the modules in progress and split
the rest of `shuyi-ui`'s marked paths into a new ticket, `MVP`, in
2005's `blocked_by` and 3938's.

## Implementation steps

1. List the crate's marked paths (`grep -n` the marker in
   `tools/exhaustive.ron`, read to its group's end), by type name.
2. For each name, read its definition and its paths: argue or move it.
3. Regroup the lines under their reasons, the marker's lines shrinking;
   remove the marker when its group is empty.
4. `cargo test -p xtask` (its test reads the real file) and the gates.

## Acceptance criteria

- [ ] `shuyi-ui`'s lists in `tools/exhaustive.ron` hold no
      `// Not argued yet` comment, and every `plain`, `closed` or `private`
      path in them sits under a reason (an `open` path is 3904's).
- [ ] Each moved type has a constructor test and a `Breaking:` line with
      a `migration` block; or the notes say none moved.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `exhaustive.rs`'s test of the real file passes; a moved type's
  constructor test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
