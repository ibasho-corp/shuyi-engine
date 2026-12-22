---
id: "4086"
title: "shuyi export and bench empty only the folders an earlier run of theirs made"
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

# 4086 — export and bench empty only what they made

## Context

Found while working 4077, by reading the code. `export` and `bench` take a
folder from `--out` and remove a whole folder inside it under a name they
compose, without asking what is there:

| Where | What it removes |
| ----- | --------------- |
| `export/desktop.rs` (`pack` for each desktop system, through `export.rs`'s `fresh`) | `<out>/<bin>-<version>[-<edition>]-<target>` |
| `export/web.rs` (`fresh`) | the same, for the web |
| `export/playdate.rs` (the `.pdx` it is about to make) | `<out>/<name>.pdx` |
| `bench.rs` (`Built::play`) | `<out>/runs/<run's folder>` |
| `bench.rs` (`Built::play_long`) | `<out>/long-runs/<scenario>-<1 or 2>` |

A folder of the maker's under one of those names is deleted. It takes that
exact name, so it is far less likely than 4077's `--audio .`, but it is the
same class (`AGENTS.md` rule 14). 4077 left it out: its Scope names four
places, and these need a proof chosen for each, since a marker in a package's
folder would ship with it.

Not in the class: `export`'s folders under Cargo's target directory and its
recipients' copies under `dist/recipients`, which are the tool's own.

## Nick input

None.

## Scope

**In:**

- Each removal in the table goes through `contract::paths::readied`
  (ADR-0253), with a proof that an earlier run made the folder and that
  ships nothing extra: for `export`, its `export-report.json` in `<out>`
  naming the folder; for the `.pdx`, its `pdxinfo`; for `bench`, a marker in
  `runs` and `long-runs`.
- A `Behaviour:` line: a folder left by an older version, with no proof, is
  refused once, or accepted if the proof above already exists for it.

**Out (do not do):**

- `web.dist`, `bake --audio`, `reveal` and `private_assets` (4077).

## Implementation steps

1. Give each place in the table its proof and call `readied`.
2. Lower the counts, and rewrite the reasons, in `contract/paths.rs`'s
   `REMOVES_FOLDERS`.

## Acceptance criteria

- [ ] A folder of files under each name in the table, which no run made, is refused and keeps every file.
- [ ] A second `export` and a second `bench` into the same `--out` work.
- [ ] A package holds no file it didn't hold before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: each name in the table, unproven and proven.
- **Guard:** 4077's `REMOVES_FOLDERS` test, with each entry's reason true.

## Completion notes
