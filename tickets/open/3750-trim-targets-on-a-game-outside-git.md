---
id: "3750"
title: "A new game's gates pass before it is in git: trim-targets has nothing to trim and says so with exit 0"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3750 — trim-targets on a game outside git

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 8):
the game was made with `shuyi new --no-input --no-github`, which makes no
git repository. Its `AGENTS.md` runs the gates, "then `cargo shuyi
trim-targets`". The fresh agent ran every gate and then that, which
failed:

```text
trim-targets: error[SH1010]: …\box-pusher is in no git repository
  help: put the game in git (`git init`, or `shuyi repos`), then run the same command again
```

exit 3. The agent reported the game done "but for `trim-targets`". A
game with no git repository has no other worktrees, so there is nothing
to trim: the command's job is done, not refused.

Friction, not a break (the eval's `Gates` check doesn't run it).

## Nick input

`None.`

## Scope

**In:**
- `trim-targets` (`crates/cli/src/worktrees/command.rs`) on a game in no
  git repository prints that there are no other worktrees to trim and
  exits 0, with a `limits` line saying git wasn't found. Other commands
  that need git (`worktrees`, `repos`) keep SH1010.
- A test: `trim-targets` in a folder outside git.

**Out (do not do):**
- `shuyi new` running `git init` (a choice of its own, with `--no-github`'s
  meaning).

## Implementation steps

1. Branch on "no repository" in `trim-targets` before it lists worktrees.
2. The test; the command's line in the template's `AGENTS.md` if it
   promises otherwise.

## Acceptance criteria

- [ ] `cargo shuyi trim-targets` in a game outside git exits 0 and says
      why it trimmed nothing.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `trim-targets` outside git; inside git, unchanged.

## Completion notes
