---
id: "2635"
title: "Chat for online games, sans-IO: near, party, world and whisper channels, length and rate limits, mute and block per account, relayed and never stored"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2633"]
nick_input: none
completed:
---

# 2635 — Chat: channels, limits, mute and block

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's chat is
  **free text, unfiltered**, with **mute and block**, and **no
  reports** ("nobody gonna read reports"). Messages are relayed, never
  stored on the server. The decision flags online-safety law for a
  lawyer's look before delve is announced; what the engine gives is an
  operator's ban (2633, 2636).
- ADR-0006 §8 planned chat "with a word filter (`rustrict`), block, mute
  and report, and a moderation hook". 1149 (parked) builds that whole
  set over sessions and lobbies. This ticket is the smaller, ready part
  it builds on: channels, limits, mute and block, and a **filter hook**
  that passes everything by default. 1149 is amended to add `rustrict`
  behind that hook, reports and its lobby channels on top of this.
- It builds on 2633's `AccountId` (mutes and blocks are kept per
  account, so they survive a new session) and on 2631's `PlayerId` and
  `Audience`, without depending on the world: the game tells chat who is
  "near" and who is in a party.
- `grep -rnw` over `tickets/open` for `Chat`, `ChatChannel`, `Mute`,
  `Block`: 1149 (parked, amended as above), 2346 (typing text, the
  client's side), 3272 (the chat panel on screen), and 2766 (the
  message log the panel builds on).

**Who uses it**: any online game with talking: a shared world (delve),
trails' rooms if Nick ever wants chat there, an online board game's
table, a co-op game's party.

## Nick input

None.

## Scope

**In:** `shuyi_net::chat`, pure.

- **`Channel`**: `Near`, `Party`, `World`, `Whisper(name)`
  (`#[non_exhaustive]`). A game turns channels off in `ChatConfig`
  (delve keeps all four).
- **`trait ChatPlaces`**, what the game answers: `near(&self, speaker:
  AccountId) -> Vec<AccountId>`, `party(&self, speaker) ->
  Vec<AccountId>`, `by_name(&self, name: &str) -> Option<AccountId>` (a
  whisper names a character, never an account), and `name(&self, id)
  -> String`.
- **`Chat`**, the server side:
  - `say(speaker, channel, text, places, now_step) -> Result<Vec<(AccountId,
    ChatLine)>, ChatRefused>`: whom to send the line to. `ChatLine {
    from_name, channel, text }`; never the speaker's `AccountId`;
  - **limits** in `ChatConfig` (`#[non_exhaustive]`, `Default`):
    `max_chars` 200 (counted in `char`s, after trimming; an empty line
    is refused); every control character is stripped (no line breaks,
    no escapes); `per_window` 5 lines per `window_steps`
    (20 steps, five seconds at 4 a second); `world_per_window` 2 (the
    whole world hears it);
  - `ChatRefused`: `TooLong`, `Empty`, `TooFast { wait_steps }`,
    `NoSuchName`, `ChannelOff`, `Banned`, as text keys for the player;
  - **mute and block**, per account: `mute(who, whom)` hides `whom`'s
    lines from `who` on every channel; `block(who, whom)` mutes, and
    also refuses whispers between them both ways and tells the game
    (`blocked(a, b) -> bool`) so it can keep them out of one party (delve
    does, 3603). `unmute`, `unblock`, and `lists(who)`; at most 500 per
    account;
  - **the filter hook**: `trait ChatFilter { fn check(&self, text: &str)
    -> FilterVerdict }` with `Pass`, `Replace(String)` and
    `Refuse(text key)`; `NoFilter` passes everything and is the default.
    Delve sets none (Nick's decision); 1149 adds a `rustrict` filter.
  - `forget(account)`: removes an account from every list (2633's
    `delete`).
- **Never stored:** `Chat` keeps no line after `say` returns; only the
  rate windows and the lists. The lists serialize (2631's byte form,
  with a version byte) for 2637; the rate windows don't.
- **Wire messages** `Say { channel, text }`, `Line(ChatLine)`,
  `Refused(ChatRefused)`, `Mute`, `Unmute`, `Block`, `Unblock`,
  `Lists`, in `chat::wire`, with a version byte.

**Out (do not do):**
- A word filter, reports, a moderation queue, lobby and friend
  channels (1149, parked).
- Keeping or logging any line (never).
- The chat panel and the text line (3272).
- Voice (2910, parked research).

`ChatConfig`, `Channel`, `ChatRefused` and `FilterVerdict` are
`#[non_exhaustive]`; `ChatLine` too.

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. Read 2633's `account` module and 2631's `world` module.
2. `chat.rs`: the types, `Chat`, the limits, mute and block, the hook.
3. `chat/wire.rs`.
4. Tests and the module's docs, with a worked example over a tiny
   `ChatPlaces` of three players.

## Acceptance criteria

- [ ] `Near` reaches the accounts `near` returns and no other; `Party`
      likewise; `World` everyone; a whisper only its one target.
- [ ] A muted speaker's lines reach the muter on no channel; a blocked
      pair can whisper neither way, and `blocked` says so both ways.
- [ ] A 201-character line is refused `TooLong`; a line of spaces
      `Empty`; a sixth line in five seconds `TooFast` with the steps to
      wait; a third world line `TooFast`.
- [ ] A line with a line break or an escape character arrives without
      it.
- [ ] `NoFilter` passes a line unchanged; a test filter's `Replace` and
      `Refuse` are honoured.
- [ ] After `say`, no part of `Chat`'s saved bytes holds the line's text
      (a test searches them).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `chat/tests.rs` (each case above).
- Property (proptest): random text (any `char`s) never panics `say`, and
  what arrives is at most `max_chars` and holds no control character.

## Completion notes
