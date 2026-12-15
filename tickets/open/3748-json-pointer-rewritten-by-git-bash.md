---
id: "3748"
title: "A JSON Pointer that Git Bash rewrote into a Windows path is read back, or SH0005 says what happened"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3748 — A JSON Pointer rewritten by Git Bash

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 5)
ran on Windows, where Claude Code's shell is Git Bash. The agent ran
`cargo shuyi scene --script "…" --path /won`, and Git Bash's MSYS layer
rewrote the argument `/won` into `C:/Program Files/Git/won` before cargo
saw it. The answer:

```text
scene: error[SH0005]: `C:/Program Files/Git/won` is no JSON Pointer: one is empty, or starts with `/` (`/hero/x`)
```

The agent read the data from `--json` instead. Every agent on Windows
with Git Bash meets this on `--path`, on `--shape` and on any other
argument that is a pointer, and nothing in the message says that the
shell, not the agent, changed it. (This repository's agents know it
already; a game's don't.)

Friction, not a break.

## Nick input

`None.`

## Scope

**In:**
- Where a pointer argument is parsed (`crates/cli/src/contract/session.rs`,
  line ~114, and every other reader of a pointer argument: grep them),
  one function recognises an MSYS rewrite: on Windows, an argument that
  starts with the Git for Windows install's root (read from
  `EXEPATH`/`MSYSTEM`'s environment, or the form `<drive>:/…/Git/<rest>`)
  is read back as `/<rest>`, and the answer's `limits` says it did.
- If that proves unsafe, the SH0005 help instead names the cause and the
  fix (`MSYS_NO_PATHCONV=1`, or a pointer without its leading slash
  where the tool takes one).
- `crates/cli/errors/SH0005.md` (or its page) says so either way.

**Out (do not do):**
- Changing the pointer syntax.

## Implementation steps

1. List every argument that takes a pointer.
2. One parser for them, with the rewrite check.
3. Tests with a rewritten argument.

## Acceptance criteria

- [ ] `--path "C:/Program Files/Git/won"` on Windows under Git Bash reads
      `/won` with a limit saying so, or fails with SH0005 naming Git Bash
      and the fix.
- [ ] Every pointer argument goes through the one parser (a test lists
      them).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the rewrite check, with and without the environment.

## Completion notes
