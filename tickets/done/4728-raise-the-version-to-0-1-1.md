---
id: "4728"
title: "The engine's version is 0.1.1 everywhere, before the release"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["4593", "3052", "4703", "4726", "2028"]
nick_input: sign-off
completed: 2026-12-27
---

# 4728 — Raise the version to 0.1.1

## Context

Split out of 4727 (the release of 0.1.1), as its Scope says: 4727 closes
after the publish, and a `[NNNN] …` pull request must move its ticket to
`done/`. This raise must be on `main` before the tag. The way is
[`docs/releasing.md`](../../docs/releasing.md)'s *Before a release*, step 1
(4703).

The number is Nick's: 0.1.1, with 3052 counted as a fix
(`D-2026-12-26.1`). `cargo xtask check-publish --bump` prints 0.2.0 for
3052, and only warns of it in a patch (ADR-0264).

## Nick input

**Sign-off:** this pull request merges on Nick's go for the release alone,
as the last one before the release commit. Its merge is the release commit.

## Scope

**In:**
- `cargo xtask set-version 0.1.1`, and the golden session's two stamps.

**Out (do not do):**
- Anything else: 4727 holds the release's checks, its texts and the tag.

## Implementation steps

1. `cargo xtask set-version 0.1.1`.
2. `SHUYI_BLESS=1 cargo test -p hello-grid --test golden`.

## Acceptance criteria

- [x] The workspace's version, the engine's exact pins and every kept lock
      that holds an engine crate say 0.1.1, and no outside package moved.
- [x] The golden session's diff changes only its `engine` and `game` stamps.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` passes locally.

## Tests required

- None new: the golden session plays with its new stamps.

## Completion notes

The two commands, and nothing else: the root `Cargo.toml`, 16 locks and the
golden session. Each lock's diff is the engine's own versions alone.

Book: none, no public item changed
Skills: none, no schema, template, format or problem code changed

No break, and no change a game sees.

Follow-ups: none
