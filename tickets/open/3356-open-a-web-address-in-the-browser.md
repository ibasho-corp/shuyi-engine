---
id: "3356"
title: "A screen opens a web address in the player's browser: Ctx::open_link, the desktop's system browser, a new tab on the web, and refused where there is none"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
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
  files through `Ctx` (`crates/ui/src/ctx.rs`, `crates/ui/src/player_files.rs`),
  `App` carries the requests out after the frame
  (`crates/platform/src/app.rs`, `carry_out_file_requests`), and the
  backend opens a folder in the system's file manager
  (`Platform::open_folder`; the desktop's in
  `crates/app/src/player_files/native.rs` with `explorer`, `open`,
  `xdg-open`). The web's file plugin is our own JS,
  `crates/cli/web/player-files.js`. Opening a link follows the same
  path.
- A request runs after the frame, so what became of it can't be
  `Ctx::open_link`'s return value. `open_folder`'s failure is only logged.
  `offer_file` answers: `App` puts a `SystemEvent::FileOffered` in
  `lists.answers`, the game's system hook hears it in the next frame, and
  a session record keeps it. A link answers the same way.
- `grep -rnw` over `tickets/open` for `open_link`, `open_url`,
  `OpenLink`: none.

**Who uses it**: a sign-in through a provider (delve, 3607), a credits
screen's links, a "wishlist us" button on a demo's end screen, a link to
a game's manual or its privacy page.

Amended 2026-12-22 (audit): the answer comes back as a system event, the
web call can tell a blocked tab from an opened one, and no address reaches
`cmd`.

## Nick input

None.

## Scope

**In:**
- **`Ctx::open_link(&mut self, url: &str) -> Result<(), LinkRefused>`**:
  only `https://` addresses (and `http://127.0.0.1` / `http://localhost`
  in a debug build, for tests); anything else is refused at once with
  `LinkRefused::NotHttps`. An address holding whitespace, a control
  character, a double quote, `<`, `>` or a backslash is refused with
  `BadAddress`: a well-formed one has them percent-encoded, and a link
  may come from a server. At most one a second; more are refused with
  `TooSoon` (a screen in a loop never floods the browser). The request
  joins the file requests' list as `FileRequest::OpenLink(String)`.
- **The answer, `SystemEvent::LinkOpened(LinkAnswer)`**, with
  `LinkAnswer::{Opened, Blocked, Failed(String)}`, one for each accepted
  request, pushed through `lists.answers` in `carry_out_file_requests` as
  `FileOffered` is. `App::on_system_event` matches `SystemEvent` in full,
  so it gains an arm. On the desktop `Opened` says the system's opener
  started, no more.
- **`Platform::open_link(&mut self, url: &str) -> Option<LinkAnswer>`**,
  `None` when the answer comes through `system_events` (the headless
  backend playing a session record), as `offer_file`'s. By default
  `Failed` ("no browser here").
- **Desktop** (`shuyi-app`): the system's opener, run with the address as
  one argument: `rundll32 url.dll,FileProtocolHandler <url>` on Windows
  (`explorer` is wrong for links), `open` on macOS, `xdg-open` on Linux.
  Never `cmd /c start`: `cmd` parses its command line itself, so an `&`
  in an address would start a second command. No new dependency.
- **Web**: our own JS, a function added to `player-files.js` (or a small
  plugin of its own, loaded by `crates/cli/web/index.html`): `const w =
  window.open(url, "_blank"); if (w) w.opener = null;`, and `Blocked` is
  `w === null`. Not the `noopener` feature: by the HTML standard
  `window.open` then returns null for a tab that opened too, so every
  link would read as blocked. A browser may block a tab not opened by a
  click: the request is carried out in the frame that took the press, and
  a screen that hears `Blocked` can show the link as text.
- **Elsewhere** (headless, the Playdate): `Failed`; `PlatformFacts` gains
  `can_open_links: bool` so a screen hides the button
  (`ctx.platform`, ADR-0060).
- The harness and the headless platform record the links asked for, so a
  test reads them, and answer what a test tells them to (`Opened`,
  `Blocked`), as they answer an ask for a file.

**Out (do not do):**
- An in-game browser or web view.
- Opening links the game got from the network without the game's say:
  the engine opens what the screen passes; delve only passes its own
  server's link (3607).
- HTTP requests from the game (2601, parked).

`LinkRefused` and `LinkAnswer` are `#[non_exhaustive]`.

## Implementation steps

1. Read the offered file's path end to end: `Ctx::offer_file` →
   `FileRequest` → `App` → `Platform::offer_file` → the backends →
   `SystemEvent::FileOffered`, and `open_folder`'s desktop command.
2. Add `open_link` at each layer, with the refusals and the answer.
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
- [ ] An address with a space, a double quote or a backslash is refused
      `BadAddress`, and nothing reaches the platform.
- [ ] On the desktop, `https://x.test/?a=1&b=2` is one whole argument of
      the opener, and the opener is never `cmd` (a unit test of the built
      command, not a real browser).
- [ ] A screen's game hears one `LinkOpened` for each accepted link in the
      next frame, and a session record played back gives the same answer.
- [ ] In the web build, a click opens a new tab and answers `Opened`, and
      with `window.open` stubbed to return null the answer is `Blocked`
      (checked in the browser pane or headless Chromium, the steps in the
      completion notes).
- [ ] `can_open_links` is false on the headless platform and the
      Playdate, true on desktop and web.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass, `wasm` and `web-render` included.

## Tests required

- Unit: the refusals in `Ctx`; the desktop's command builder.
- Integration: a harness test of a screen with a link button, answered
  `Opened` and `Blocked`; the answer in the session record's tests
  (`crates/platform/src/session/tests.rs`).

## Completion notes
