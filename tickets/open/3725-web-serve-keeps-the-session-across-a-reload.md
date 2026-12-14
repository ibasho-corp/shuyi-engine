---
id: "3725"
title: "`shuyi web --serve` keeps the session across the page's reload, and the new build replays it to the same moment"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2528", "3724"]
nick_input: none
completed:
---

# 3725 — `web --serve` keeps the session across the page's reload

## Context

[ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md)
makes code reload a rebuild that replays the session to the same moment
(2905, `docs/research/2905-code-reload.md`). 3724 builds it on the
desktop: the resume (`SHUYI_RESUME`), and the replay that plays on past
the first difference (`Check::PlayOn` in 2357's replay).

The web needs the same, and 2528 builds the loop it runs in: `shuyi web
--serve` rebuilds the web build on a change and its dev script
(`crates/cli/web/dev.js`, served at `/__shuyi/dev.js`, never in the
folder) calls `location.reload()` when the build number moves. The game
then starts over: a page keeps nothing between two loads, and 2519 gives
the web's records only as a download (`crates/app/src/sessions/web.rs`).
2528's Out leaves keeping the game's state across the reload to 2905,
which leaves it here.

What holds the record across the reload (the research, *The web*): the
tab's `sessionStorage`, which a reload keeps and closing the tab drops.
A 10-minute record is about 0.5 MB and a whole one (`MAX_SESSION_FRAMES`,
an hour) about 3 MB, under the 5 MB a browser gives an origin there. The
web build has no `wasm-bindgen` (`AGENTS.md`, *Environment*), so the
page and the game talk through a JS plugin of our own, as
`crates/cli/web/player-files.js` and `storage.js` do.

The time to the same frame is 2916's web rebuild (1.3 s in `dev`, 0.2–0.5
s to fetch the files), the page's load and the replay in wasm, which the
research couldn't measure (2528 isn't built). This ticket measures it.

The code pad (ADR-0126) is a Codespace with no window, where a reader
uses the web build: after this ticket, a rebuild there reloads the page
at the moment they were at.

## Nick input

None.

## Scope

**In:**
- **The record out of the game** (`shuyi-app`, web only): a function the
  page can call, through a JS plugin (`crates/cli/web/session.js`, new,
  in `SHELL` like the others), that hands the game's record so far as
  RON text, when debug tools are on and the game records; nothing
  otherwise.
- **Kept across the reload** (`dev.js`, 2528's): before it calls
  `location.reload()` for a new build, it asks for the record and keeps
  it in `sessionStorage` under `shuyi.resume`. A record over 4 MB is not
  kept, with a console warning saying so.
- **Into the new build** (`session.js` and `shuyi-app`): at its start,
  before the game's load, a debug web build takes `shuyi.resume` from
  `sessionStorage` (and removes it, so a later reload of the page by hand
  starts over), and resumes from it as 3724's `SHUYI_RESUME` does: the
  replay with `Check::PlayOn`, the swap, and its line, logged to the
  console, which 2528 sends to the terminal.
- **Only `--serve`:** `dev.js` is the only writer of `shuyi.resume`, so a
  page served any other way never resumes.
- **The measure:** on Hello, Grid under `cargo shuyi web --serve`, after a
  minute and after ten minutes of play, the time from a save to the same
  frame (the rebuild, the reload, the replay), in the PR and in
  `docs/formats.md`'s *Reloading code* (3724's section).
- **Docs:** `crates/cli/web/README.md` (the plugin), `docs/formats.md`'s
  *Reloading code* (the web), and the line in `docs/contract.md` that
  names `web --serve`.

**Out (do not do):**
- the desktop: 3724; the MCP session: 3726;
- keeping the record for a page reloaded by hand, or across tabs;
- a release build, or a page not served by `--serve`;
- assets reloaded in a running page without a rebuild.

**Estimated size:** about 800 lines (code 350, tests 300, docs 150).

## Implementation steps

1. Read ADR-0177, 3724's resume and `Check`, 2528's `serve.rs` and
   `dev.js`, `crates/app/src/sessions/web.rs`, and how a plugin of ours
   reaches the wasm (`player-files.js` and `crates/app/src/player_files/web.rs`).
2. `session.js` and its Rust side: the record out, the resume text in.
3. `dev.js` keeps the record before its reload.
4. The resume at the web build's start.
5. Measure it on Hello, Grid, and write the docs.

## Acceptance criteria

- [ ] By hand in the browser pane on Hello, Grid under `web --serve`: play
      to its stage, change a line of its Rust, and after the reload the
      game is on the stage at the frame it was on, the console (and the
      terminal) has the resume line.
- [ ] A reload by hand afterwards starts the game at its title.
- [ ] A record over 4 MB isn't kept, and the console says so.
- [ ] A release build, and a page served without `--serve`, never resume.
- [ ] The times after a minute and after ten minutes of play are in the PR
      and `docs/formats.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the record's text handed out and read back equal; the 4 MB limit.
- Snapshot / integration: `dev.js` served with its new lines (2528's
  tests of the served script); the web build's resume from a record
  given to it, on the native side of the same code where it can run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
