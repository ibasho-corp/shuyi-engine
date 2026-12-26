---
id: "3607"
title: "delve online: sign in with GitHub or Discord from the title screen, play in the shared world on desktop and the web, chat, mute and block, delete your account, and the privacy page"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3605", "3606", "3356", "3272", "2617", "1142", "2638"]
nick_input: none
completed:
---

# 3607 — delve online

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's players
  sign in through GitHub or Discord, chat in free text with mute and
  block, and can delete their account.
- Trails' online client (2790) is the pattern for the transport: the
  native WebSocket client (2617, behind `net`) and the web one through
  our JS plugin (1142), a server address in the client's `server.ron`,
  the connection's states on screen. Delve's screens already read a
  `WorldClient` (3605), so going online changes the transport and adds
  sign-in, chat with people, and the account screens.
- Sign-in (2634): the game sends `SignIn { provider }`, receives a link,
  opens it in the browser (3356), and waits on its connection for
  `SignedIn { token }`; it keeps the token in its save and sends `Resume`
  next time. 2634 has two ways back from the provider; one of them is a
  static page on the game's Pages site, written here.

## Nick input

None. (3609 has Nick register the OAuth apps.)

## Scope

**In:** in `examples/delve`.

- **`files/server.ron`** (the client's): the server's `wss://` address,
  as trails' is; a dev build may point at `ws://127.0.0.1:7778`.
- **Title:** "Play online" beside "Play alone". It connects; a known
  token resumes at once; otherwise **the sign-in screen**: "Sign in with
  GitHub" and "Sign in with Discord", a line saying what is kept (no
  password, no email; the provider's id as a keyed hash) with a link to
  the privacy page, then "Waiting for your browser…" with Cancel and the
  link shown as text (when the game hears `SystemEvent::LinkOpened` with
  `Blocked` or `Failed`, or `can_open_links` is false; 3356, done first,
  adds them).
- **The token:** kept in the player's save through the engine's storage
  (the same place on desktop and web as the game's other files), never
  in a log; "Sign out" forgets it and sends `SignOut`.
- **Playing online:** the screens of 3605 over a `WorldClient` on the
  network transport; the connection's states (connecting, signed in,
  lost, retrying; trails' wording style); "Replaced" (2636) shown as
  "You signed in somewhere else".
- **Chat:** the `ChatPanel` (3272) with delve's four channels and the
  world's messages; a typed line to `Say`; refusals (`TooFast`,
  `TooLong`) shown as text; `/w name` or a channel picker for whispers
  (the design's words).
- **Mute and block:** from a character's name in the panel or a list:
  mute, unmute, block, unblock, and a screen listing both (2635's
  `Lists`).
- **Account:** "Delete my account and character", with a confirmation
  that says it can't be undone, then `DeleteAccount` and back to the
  title.
- **The way-back page:** `examples/delve/web/auth.html`, deployed with
  delve's web build to Pages: it reads `code` and `state` from its
  address and posts them to the server's `/auth/finish` (2634), then
  says the game's line to go back. Plain JS of our own, no library.
- **The privacy page:** `site/content/examples/delve-privacy.md`: what
  the server keeps (the keyed hash, the character, mutes and blocks,
  last seen), what it never keeps (passwords, emails, chat lines,
  addresses beyond memory for limits), how to delete, and who runs it.
  It also says that a deleted account and its character stay in the
  server's backups for up to seven days (2637), and that a banned
  account's hashed id is kept while the ban lasts, for ever if the ban has
  no end (2633).
  Linked from the sign-in screen and delve's site card.
- **Chat is unfiltered:** the sign-in screen says that players type
  freely and that mute and block are there (Nick's decision).
- **United States only** (Nick's decision of 2026-11-28, *delve is
  offered in the United States only*): the title's "Play online", the
  sign-in screen, the site card and the privacy page say so. A
  connection refused with `Region` (2638) shows a screen saying delve
  online isn't offered in the player's country, with "Play alone"
  offered instead. The privacy page says the address's country is looked
  up when connecting and never kept, and gives DB-IP's credit line.
  `server.ron`'s dev address on 127.0.0.1 is admitted by 2638's
  `allow_local`.

**Out (do not do):**
- Registering the OAuth apps, the production server (3609).
- A word filter or reports (1149, parked; Nick's decision).
- Password or email sign-in (never).

**Estimated size:** about 1,300 lines (code 650, tests 450, pages and
docs 200).

**Split:** past 1,000 lines, split off mute and block and the account
screens into a new ticket that 3609 then also waits for.

## Implementation steps

1. Read 2790's completed client (its `server.ron`, connection states and
   tests), 2634's flow and wire, 2635's wire, 3356's `open_link`.
2. The transport under 3605's screens; the connection states.
3. Sign-in, the token, sign out.
4. Chat; mute and block.
5. Deleting the account.
6. `auth.html`, the privacy page, the site card's links.
7. Tests against `delve-server` (3606) with `FakeProvider`.

## Acceptance criteria

- [ ] Against a local `delve-server` with `FakeProvider`, a desktop
      client signs in (the harness records the link opened, a test
      follows it), plays, quits, and resumes with the token as the same
      character.
- [ ] The web build signs in through `auth.html` against a local server
      (checked in the browser pane; the steps in the completion notes).
- [ ] Two clients chat on each channel; a muted player's lines don't
      show; a blocked player can't whisper.
- [ ] Deleting the account asks once, then the same provider signs in as
      a new player with no character.
- [ ] No token appears in any log or in `en.ron`'s formatted lines (a
      test captures the log).
- [ ] The privacy page states what is kept, matching 2633's `Account` and
      2635's lists field by field.
- [ ] Against a local server with `allow: ["US"]` and `allow_local:
      false`, the client shows the region screen and offers "Play
      alone".
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass, `wasm` and `web-render` included.

## Tests required

- Integration: `tests/it/online.rs` against the server binary on
  127.0.0.1 (sign in, resume, chat, mute, block, delete).
- Unit: the sign-in screen's states; the token's storage.

## Completion notes
