---
id: "3356"
title: "A screen opens a web address in the player's browser: Ctx::open_link, the desktop's system browser, a new tab on the web, and refused where there is none"
type: feature
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3356 — Open a web address in the player's browser

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's players
  sign in through GitHub or Discord. 2634's sign-in hands the game a
  link that the player opens in their browser; nothing in the engine
  can open one today.
- What exists, checked on this commit: a screen asks for its player's
  files through `Ctx` (`crates/ui/src/ctx.rs`: `FileRequest::OpenFolder`
  pushed at line 1479, `crates/ui/src/player_files.rs`), `App` carries
  the requests out after the frame (`crates/platform/src/app.rs`,
  `carry_out_file_requests`, line 1110), and the backend opens a folder
  in the system's file manager (`Platform::open_folder`,
  `crates/platform/src/platform.rs` line 493; the desktop's in
  `crates/app/src/player_files.rs` with `explorer`, `open`,
  `xdg-open`). The web's file plugin is our own JS,
  `crates/cli/web/player-files.js`. Opening a link follows the same
  path.
- `grep -rnw` over `tickets/open` for `open_link`, `open_url`,
  `OpenLink`: none.

**Who uses it**: a sign-in through a provider (delve, 3607), a credits
screen's links, a "wishlist us" button on a demo's end screen, a link to
a game's manual or its privacy page.

## Nick input

None.

## Scope

**In:**
- **`Ctx::open_link(&mut self, url: &str) -> Result<(), LinkRefused>`**:
  only `https://` addresses (and `http://127.0.0.1` / `http://localhost`
  in a debug build, for tests); anything else is refused at once with
  `LinkRefused::NotHttps`. At most one a second; more are refused with
  `TooSoon` (a screen in a loop never floods the browser). The request
  joins the file requests' list (`FileRequest::OpenLink(String)` or a
  list of its own; say which in the completion notes).
- **`Platform::open_link(&mut self, url: &str) -> Result<(), String>`**,
  with a default that refuses ("no browser here"), as `open_folder`'s.
- **Desktop** (`shuyi-app`): the system's browser, through the same
  commands as `open_folder` (`explorer` on Windows is wrong for links:
  use `rundll32 url.dll,FileProtocolHandler <url>` or `cmd /c start ""
  <url>`, with the address passed as one argument and never through a
  shell string; `open` on macOS; `xdg-open` on Linux). No new
  dependency.
- **Web**: our own JS, a function added to `player-files.js` (or a small
  plugin of its own, loaded by `crates/cli/web/index.html`) that calls
  `window.open(url, "_blank", "noopener")`. A browser may block a
  pop-up not started by a click: the request is carried out inside the
  frame that took the press when the backend can, else the function
  returns blocked and the screen hears `Blocked` and can show the link as
  text. Say in the completion notes which it is.
- **Elsewhere** (headless, the Playdate): refused; `PlatformFacts` gains
  `can_open_links: bool` so a screen hides the button
  (`ctx.platform`, ADR-0060).
- The harness and the headless platform record the links asked for, so a
  test reads them.

**Out (do not do):**
- An in-game browser or web view.
- Opening links the game got from the network without the game's say:
  the engine opens what the screen passes; delve only passes its own
  server's link (3607).
- HTTP requests from the game (2601, parked).

`LinkRefused` is `#[non_exhaustive]`.

## Implementation steps

1. Read the folder path end to end: `Ctx` → `FileRequest` → `App` →
   `Platform::open_folder` → the desktop and web backends.
2. Add `open_link` at each layer, with the refusals.
3. The desktop commands; the web function.
4. `PlatformFacts::can_open_links`.
5. Tests; a line in the `shuyi-ui` docs where `open_folder` is.

## Acceptance criteria

- [ ] A screen's `open_link("https://example.org/x")` reaches the
      harness's recorded links once.
- [ ] `open_link("file:///etc/passwd")`, `javascript:…` and a
      `http://` address other than localhost are refused `NotHttps`, and
      nothing reaches the platform.
- [ ] Two links in one second: the second is refused `TooSoon`.
- [ ] On the desktop, an address with spaces, `&` and quotes opens as
      one argument (a unit test of the built command line, not a real
      browser).
- [ ] The web build opens a new tab from a click (checked in the browser
      pane, the steps in the completion notes).
- [ ] `can_open_links` is false on the headless platform and the
      Playdate, true on desktop and web.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass, `wasm` and `web-render` included.

## Tests required

- Unit: the refusals in `Ctx`; the desktop's command builder.
- Integration: a harness test of a screen with a link button.

## Completion notes
