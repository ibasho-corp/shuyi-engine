---
id: "4906"
title: "A new game's first picture is its web page, after one compile of the engine instead of three"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2528"]
nick_input: none
completed:
---

# 4906 — A new game's first picture is its web page, after one compile of the engine instead of three

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

The video's author gave one prompt and played in a browser [12:42]
(`docs/research/first-hour.md`). A new game here compiles the engine three
times before that: for the window, for the game's tools and for the web. In
our trial the first compile took 11 min 20 s and the first web build 8 min
43 s more, on a busy PC.

The installed `shuyi` runs `web` without the game's own tool program
(`crates/cli/src/lib.rs`, where `web` is dispatched), so the web page can be
the first and only compile.

## Nick input

`None.`

## Scope

**In:**
- `shuyi web --serve` (2528) is the first command a new game names, for
  people and for agents. The window comes second, under its own heading.
- The `cargo shuyi` alias stops hiding cargo's progress.
- CI times the way from `shuyi new` to a running page, with a limit.

**Out (do not do):**
- Making the engine compile faster (3383, 3384, 4266).
- Shipping the engine already compiled.

## Implementation steps

1. `templates/shuyi-default/base/README.md`: the first command becomes `shuyi web --serve --open`. `cargo run` moves under a heading *In a window*.
2. `templates/shuyi-default/base/AGENTS.md`: one line before the checks: "Start `shuyi web --serve --json` in the background before you write the first line, and write while it compiles. Give the developer its address in your first answer, and open the page for them once. After that open no window and no tab: end each answer with the address, the build's number, and the one thing to try." (On the streams behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md), a compile began only when the developer asked to play, and two finished games stood unplayed for 18 and 32 minutes.)
3. `crates/cli/src/contract/new.rs`: the closing text of `shuyi new` starts with the same command. Its test follows.
4. `templates/shuyi-default/base/.cargo/config.toml`: drop `-q` from the alias. In 3383, strike the part that plans the same.
5. `site/content/learn/book/quick-start.md`, *Run it*: the page first, the window second. The `shuyi-new-game` skill the same.
6. `.github/workflows/ci.yml`, job `templates`: a step that runs `shuyi new`, then `shuyi web`, with an empty target folder and the crates already downloaded, and times it until the page says `data-shuyi="running"`.
7. Run that step 20 times on a branch, set its limit to the highest time plus 20 %, and write both in the completion notes. Aim: 90 s on Linux, 120 s on Windows. Later changes only lower it.
8. Bless `plans.golden`.

## Acceptance criteria

- [ ] From `shuyi new` to the running page, the made game's folder has no `target/debug/examples/tools*`: the tool program was not compiled (checked in CI).
- [ ] CI fails when that way takes longer than its limit.
- [ ] `cargo shuyi check --json` still writes only JSON on stdout.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the CI step above; `shuyi new`'s closing text; a made game's `AGENTS.md` holds the line of step 2.
- The release smoke run (`release-smoke-test`) marks a run in which the page is served only after the first edit of a game file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
