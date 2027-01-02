---
id: "4910"
title: "`shuyi web --serve --share` gives a friend a link to the game while it runs, with no account"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2528", "4909"]
nick_input: decision
completed:
---

# 4910 — `shuyi web --serve --share` gives a friend a link to the game while it runs, with no account

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

On the stream a private link was there 2½ minutes after he asked for one,
43 seconds of it uploading ([`docs/research/first-hour.md`](../../docs/research/first-hour.md)).
Another finished game of that evening reached nobody: it waited for a paid
server, though it was played against the computer. Here no command shares a game: the book
names a host and gives no steps.

Cloudflare's Quick Tunnels give a temporary address to a program on this
computer, free and with no account, through its own program `cloudflared`
(Apache-2.0). They are meant for testing: 200 requests at a time, no promise
of staying up, a new name at each start
(developers.cloudflare.com/tunnel/get-started/quick-tunnels, read
2027-01-01).

## Nick input

**Decision:** may Shuyi offer a link through Cloudflare's free tunnel, which
needs no account? The decision of 2026-11-28 allows uploads only to the
developer's own accounts, and this uses none. Recommended: yes, off unless
the person asks for it.

## Scope

**In:**
- `--share`, which needs `--serve`, and runs the `cloudflared` the person has
  installed.

**Out (do not do):**
- Installing `cloudflared`, or shipping it.
- A link that stays (3357), and rooms for friends (2653, 2790).

**Estimated size:** about 600 lines (code 250, tests 250, docs 100).

## Implementation steps

1. `crates/cli/src/web.rs`, `parse_args`: `--share`.
2. `crates/cli/src/web/share.rs`: a second listener on `127.0.0.1` with 2528's `dev` switch off. It serves files and nothing else.
3. Start `cloudflared tunnel --url http://127.0.0.1:<port>`, read the address it prints, and take only that `Host`; any other gets 403.
4. Print the address and "Anyone with this link can play while this command runs." With `--json`, one `shared` event.
5. Without `cloudflared`, serve locally and say how to get it. Stop it when the command stops.
6. `site/content/learn/book/box-pusher/10-ship.md`: *Send a friend the link* first, then the id, the checks and the release build under *Before you ship*. There and in `skills/shuyi-ship/SKILL.md`: "A game with computer players is shared as it is, with no server. Share it first; ask about online play after."

## Acceptance criteria

- [ ] With a fake program that prints an address, the event holds it, another `Host` gets 403, and `/__shuyi/log` gets 404.
- [ ] Stopping the command stops the tunnel, on Windows too.
- [ ] The arena start, opened through the link, plays a whole life with no server.
- [ ] One real run, opened on a phone, with its seconds from `building` to `shared` in the completion notes. Aim: 60 s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the fake program; the missing program; the stop.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
