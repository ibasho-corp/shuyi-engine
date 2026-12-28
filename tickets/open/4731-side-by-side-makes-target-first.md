---
id: "4731"
title: "The sound gate's builds that run at once don't fail when no cache was restored"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4731 — Builds side by side with no cache

## Context

On 0.1.1's release commit (4727), CI's `sound-parity-core` failed with no
sound judged ([run
52161035073](https://github.com/ibasho-corp/shuyi-engine/actions/runs/52161035073),
job 161293864298). The step runs two cargo commands at once through
`tools/sound-parity/side-by-side.sh` (4222): the tests, which build into
`target/`, and the light xtask, into `target/process`. The second ended
after 2 seconds:

```text
error: No such file or directory (os error 2) at path ".../target/processnU9QSG"
```

The log says "No cache found", so there was no `target/` when both started.
Cargo makes a target folder under a temporary name beside it and renames it.
Read from the log and not reproduced: the two commands likely raced to make
`target/`. A release raises the version in `Cargo.lock`, which the cache's
key reads, so it is a likely time to meet no cache.

## Nick input

None.

## Scope

**In:**
- Reproduce it first: the two commands with `target/` removed, in a loop.
- No two cargo commands started at once have to make a folder the other
  needs: `side-by-side.sh` makes `target/` before it starts them, or what
  the reproduction shows is needed.
- The class: each use of `side-by-side.sh` in `sound-parity.yml` (five), and
  any other place in `.github/`, `scripts/` or `tools/` that runs two cargo
  commands at once.

**Out (do not do):**
- Running the commands one after the other: 4222 needs the time.

## Implementation steps

1. The loop, before and after the fix.
2. The fix, in the script and not in each use.
3. A guard, as `AGENTS.md` rule 14 asks.

## Acceptance criteria

- [ ] The loop fails before the fix, and passes after it.
- [ ] A test or a check fails if the script stops making the folder first.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The guard of step 3.
