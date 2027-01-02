---
id: "4826"
title: "A web game can ask for the screen to stay on while it is played"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4826 — A web game can ask for the screen to stay on

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), from a playtest of its
   web build. It has no ticket there.
2. **The job:** a player watches a game that needs no input for minutes,
   and the tablet's screen doesn't turn off.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a game says while it runs whether the screen
   should stay on. The platform does it where it can, and a fact says where
   it can't.
5. **An example from another genre:** a visual novel on auto-play, or a
   rhythm game's song played by itself.

**Seen:** an iPad's screen turned off after about a minute without input,
with the game in full screen in Safari. Full screen and the focus don't
keep a screen on. 4825 mends the sound that was gone afterwards, and is
needed with or without this ticket.

**What browsers have:** the
[Screen Wake Lock API](https://developer.mozilla.org/en-US/docs/Web/API/Screen_Wake_Lock_API),
`navigator.wakeLock.request("screen")`.
- **Where:** Chrome 84, Firefox 126 and Safari 16.4, in a secure context. In
  a page kept on an iPhone's or iPad's home screen only since 18.4
  ([MDN's table](https://github.com/mdn/browser-compat-data/blob/main/api/WakeLock.json)).
- **A gesture first, in Safari.** WebKit grants the first request only
  shortly after a key, click or touch, and later ones of the same page
  without
  ([`WakeLock.cpp`](https://github.com/WebKit/WebKit/blob/main/Source/WebCore/Modules/screen-wake-lock/WakeLock.cpp)).
  Safari 16.4 was reported to refuse the later ones too
  ([a comment on WebKit 254545](https://bugs.webkit.org/show_bug.cgi?id=254545#c7)).
- **Released** by the browser when the page is hidden, and by the system,
  for example on a low battery. The page has to ask again.
- **In another site's frame** it needs `allow="screen-wake-lock"` on the
  frame.

**On itch.io it will be refused today.** Its game frame is on another
site's address, and on 2027-01-02 it was seen without `screen-wake-lock` in
its `allow`. Nothing in this repository can change that. So the game that
asked gets nothing from this on itch.io until itch.io adds it. It works on
a page of the game's own, and in a frame whose owner allows it.

**In the engine today:** nothing asks for it (`grep -rniE 'wake.?lock'
crates` finds nothing). [ADR-0060](../../docs/adr/0060-platform-facts-at-run-time-read-from-the-targets-profile-handed-through-setup-and-read-by-screens-never-by-rules.md)
has the facts, and `PlatformFacts::file_picker` is one the backend says, as
this one is.

## Nick input

None.

## Scope

**In:**
- **The ask:** `Ctx::keep_screen_on(bool)` in `crates/ui/src/ctx.rs`, off
  until a game calls it, and kept until the game calls it again. Unlike
  `Ctx::set_cursor` it isn't cleared each frame: a menu opened over the
  stage would else let go of it. `Ctx::keeps_screen_on()` reads it back.
- **The way to the platform:** `Frame::keep_screen_on`
  (`crates/platform/src/platform.rs`), beside `cursor`. It is `false` on a
  card's frame, on the errors', and while the game is paused without the
  focus.
- **The fact:** `PlatformFacts::keep_screen_on`, an enum of two like
  `FilePicker` with the absent one as its default, `with_keep_screen_on`,
  and `can_keep_screen_on()`. An options screen shows its row only there.
  It is true where the browser has the API in a secure context. Where the
  page can read its own policy (`document.permissionsPolicy` or
  `document.featurePolicy`, which Safari lacks) and that forbids it, it is
  false. Its docs say that the browser may still refuse: in Safari on
  itch.io the fact says yes, and the screen turns off all the same.
- **The plugin:** a new `crates/cli/web/wake-lock.js` with its Rust side in
  `crates/app`, as `lifecycle.js` has. It keeps what the game wants, and:
  - asks at once when the game does, and if that is refused, again at the
    next key, click or touch, inside its event;
  - asks again when the page is shown, and after the system released it,
    at the next gesture;
  - holds one lock at most, and lets go when the game no longer wants it, a
    grant that arrives late included;
  - is quiet: a refusal is caught, and one line of it goes in the log per
    run. Where the page can read that its policy forbids the lock, it makes
    no request at all. Safari gives the same `NotAllowedError` for the
    policy and for a missing gesture, so there it asks again at each
    gesture, one request at a time.
  - lets go when the game has stopped on an error (`data-shuyi="error"`,
    `shell.js`), as no frame tells it then.
- **Every other platform:** the ask does nothing and the fact says no. The
  headless backend keeps the last ask, for tests.
- The `allow` a host's frame needs, in `crates/cli/web/README.md`, in its
  example frame, and in `docs/targets/web.md` with the limit on itch.io.
- No `Breaking:` line is expected: `PlatformFacts` is `#[non_exhaustive]`,
  `Frame` is too, and the rest is added.

**Out (do not do):**
- The desktop (Windows, macOS, Linux), the Steam Deck and the Playdate: a
  later ticket, written when a game asks. The names above name no browser,
  so it fits them.
- A row in the engine's options screen, or asking by default.
- The video-in-a-loop trick for browsers without the API.
- Sound after the screen was off: 4825.
- Phones' browsers as a target: 2407. WebKit in CI: 3507.
- A phone's app around the web build: 4817 (parked) decides what its own
  web view allows.
- A request to itch.io: whether to write to them is Nick's.

**Estimated size:** about 700 lines (code 330, tests 250, docs 120).

## Implementation steps

1. Add the ask to `Ctx` and the fact to `PlatformFacts`, with their tests
   and rustdoc. A session record made before the fact reads as absent.
2. Carry the ask through `Game` and `App` to `Frame`, as `cursor` goes
   (`crates/platform/src/app.rs`, `frame.cursor = game.cursor()`), and keep
   it in `Headless` with a reader on `Harness`.
3. Write `wake-lock.js` from MDN and the W3C text, and its Rust side under
   `crates/app/src`. The backend's `present` (`crates/app/src/backend.rs`)
   keeps the last ask and calls the plugin only when it changes. Register it in
   `crates/cli/src/web.rs` in each list that has `lifecycle.js`, in the
   export's list (`crates/cli/src/export/tests.rs`) and in `index.html`,
   with the test that compares the functions of both sides.
4. Add its cases to `tools/web-check/js-tests/index.html`, over a fake
   `navigator.wakeLock`.
5. Write the docs, and a line in the book's list of facts
   (`site/content/learn/book/targets-and-export.md`).
6. Try it by hand in one desktop browser, and on a real iPad if there is
   one. Say in the notes which were tried.

## Acceptance criteria

- [ ] A game that never calls it makes no request.
- [ ] After `keep_screen_on(true)`, a browser that grants it has one lock.
      After `false` it has none, also if the grant arrives after the `false`.
- [ ] A first request refused for want of a gesture is made again inside the
      next key, click or touch.
- [ ] Hidden and shown again, the page has one lock again with no call from
      the game.
- [ ] Refused every time: no console error, no unhandled promise, one line
      in the log, and never two requests at once. Where the page can read
      that its policy forbids it: no request.
- [ ] Without the API, `can_keep_screen_on()` is false and the call does
      nothing. On the desktop too.
- [ ] `docs/targets/web.md` says that itch.io's frame refuses it, with the
      date it was seen, and names the `allow` a frame needs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-ui`, `shuyi-platform`): the ask is off at first, stays over a
  pushed screen, and is off on a card's frame and while paused without the
  focus; the fact's default and an old session record.
- JS (`tools/web-check/js-tests`): each criterion above about requests, on
  the fake.
- `shuyi-cli`: both sides of the plugin list the same functions and version.
- Manual, in the notes: a desktop browser, and a real iPad if there is one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*
