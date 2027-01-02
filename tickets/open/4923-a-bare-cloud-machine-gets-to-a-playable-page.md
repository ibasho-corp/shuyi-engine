---
id: "4923"
title: "A bare cloud machine gets from nothing to a playable page, without root and without a window's libraries"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2528", "4906"]
nick_input: none
completed:
---

# 4923 — A bare cloud machine gets from nothing to a playable page, without root and without a window's libraries

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

Much of the work behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md) ran on rented machines, and one game there
could not: its engine would have had to be built from source first. Our skill
covers a cloud container by `scripts/setup-linux.sh`, which installs the
window's and the sound's system libraries as root. A web build should need none
of them. Nothing measures that. In the
trial of 2027-01-02 two such libraries were found missing one failed build at a
time, and the script that installs them was never run.

## Nick input

`None.`

## Scope

**In:**
- `scripts/setup-linux.sh --web`: Rust and the web target only, without root.
- A CI leg that goes the whole way in a plain container.

**Out (do not do):**
- The desktop build there. Building the tools without the window (4266).
- Any claim of this in public text before the leg has passed for a month.

## Implementation steps

1. The `--web` option, in the template and in the repository's own copy.
2. CI: in `ubuntu:24.04` with only a C compiler, `curl` and `git`, as an ordinary user: install `shuyi`, `shuyi new`, `shuyi web`, then a headless browser reads `data-shuyi="running"`.
3. Run it 20 times on a branch, and set the limit to the highest time plus 20 %. Aim: 180 s, downloads included.
4. `skills/shuyi-new-game/SKILL.md`, its paragraph on the cloud: that command first, then how to hand back the page.

## Acceptance criteria

- [ ] The leg passes, and fails when a window library becomes needed.
- [ ] The script with `--web` never calls `sudo`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The CI leg is the test and the guard.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
