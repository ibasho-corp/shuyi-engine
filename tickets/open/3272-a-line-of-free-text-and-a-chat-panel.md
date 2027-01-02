---
id: "3272"
title: "A line of free text and a chat panel: a one-line entry for sentences with a length cap and the system keyboard, and chat lines over the message log with a channel per line"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2766", "2618", "2790", "3232", "2441"]
nick_input: none
completed:
---

# 3272 — A line of free text and a chat panel

> **Waits for trails online** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.7): delve pauses until trails, the small online game, runs on a real server (2618) and is played from its title screen (2790).

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve's players
  type to each other in free text, on four channels (near, party, world,
  whisper), with mute and block (2635 is the server's half).
- What exists, checked on this commit:
  - `crates/ui/src/widgets/name_entry.rs` (2310): `NameBox` (typed) and
    `NameEntry` (a letter grid), for names: `NameRules::allows` takes
    letters, digits, `-` and `'` only, so a sentence ("follow me, the
    door is left!") can't be typed;
  - `crates/ui/src/system_keyboard.rs`: `TextAsk` and `TextAnswer`, the
    system's own keyboard for a text box on a device without keys;
  - `FrameInput::text`: typed characters.
- 2766 (unparked by the same decision) builds `MessageLog` in
  `shuyi_ui::message_log`: lines of a text key with arguments, a colour
  role, a cap, repeats folded, the last lines in a rectangle, and a
  history screen. Chat lines are a log's lines with a speaker, a channel
  and the player's text as an argument, so the panel is built on it.
- 3232 builds `TextField`, the one editing core of every text box: a
  caret, a selection, deletes, undo, paste (from 2441), a cap, a view that scrolls to
  keep the caret seen, and its glyph look with the frame's text caret.
  The line here is that field, not a second editor.
- **Its editing keys are fixed keys, never actions** (3232's ADR). Typing
  on actions can't work: Hello, Grid's keymap binds Left to `a`, Right to
  `d`, and Confirm to Space and `z`
  (`examples/hello-grid/files/keymap.ron`), so a typed `d` would move the
  caret and a space would submit.
- **From 2346 (done):** a box takes every letter the font draws
  (`Ctx::font_draws`), and calls `Ctx::takes_text` each frame it has
  focus, so the IME is on only then.
- `grep -rnw` over `tickets/open` for `TextLine`, `ChatPanel`,
  `TextEntry`: none.

**Who uses it**: any game with chat (delve, an online board game), a
console where the player types commands, a game that asks for a
sentence (a sign's text in a building game, a note on a map: 2744's
notes on cells).

Amended 2026-12-22 (audit): `TextLine` holds 3232's `TextField` and its fixed keys, in place of an editor of its own moved by actions.

## Nick input

None.

## Scope

**In:** in `shuyi_ui::widgets`.

- **`TextLine`**, a one-line entry for free text. It holds a `TextField`
  (3232), which does the editing and the painting, and adds only:
  - what it takes: any printable character the font draws, spaces and
    punctuation, up to a cap in characters set by the screen (delve: 200,
    2635's). `Filter::new(cap)` asks the font itself but counts cells, a
    wide letter two, and a check is a plain `fn` that can't hold a cap: so
    `Filter` gains a cap in characters beside the one in cells;
  - `Submit(String)` when the field is done, `Cancelled` when it is
    cancelled; done on an empty line is `Cancelled`, never an empty
    `Submit`. While it takes typed text, no action is read;
  - on a device without keys (`ctx.platform`, ADR-0060), the Confirm
    action opens the system keyboard (`TextAsk` with the cap), whose
    answer becomes the line, and the Cancel action closes it;
  - a hint that names the field's fixed keys as the name box's does
    (`text_key_names`), and any action's through the keymap (`AGENTS.md`
    rule 8).
- **`ChatPanel`**, over 2766's `MessageLog`:
  - a line is `ChatEntry { channel: ChatStyle, from: String, text:
    String }`, shown as the game's text key (`chat.line`: `"{from}:
    {text}"` by default) with the channel's colour role; a game gives up
    to eight styles (delve: near, party, world, whisper, and system);
  - the player's own text is an argument and is never read as a text
    key or markup;
  - a filter of which styles show, set by the screen (a "party only"
    tab);
  - the panel and a `TextLine` under it, opened by an action ("talk")
    and closed when the line is cancelled; while it is open, the
    screen's other actions are not taken (focus);
  - an unread count while closed.
- Harness tests and `frame-png` snapshots of the panel at 400 × 240.

**Out (do not do):**
- The network: the panel shows what the screen gives and hands back
  what was submitted; 2635 and 3607 send and receive.
- Speech bubbles over the world (2766's Out says so too).
- A word filter (Nick's decision; 1149 for games that want one).
- Editing itself: the caret and the deletes (3232), paste and copy (2441),
  and selection with the mouse (4136, done: `TextField::point`).

`ChatEntry` and `ChatStyle` are `#[non_exhaustive]`.

**Estimated size:** about 700 lines (code 330, tests 280, docs 90).

## Implementation steps

1. Read 3232's `text_field.rs` and how `NameBox` uses it,
   `system_keyboard.rs`, and 2766's `message_log`.
2. `TextLine` over `TextField`: what it takes, its events, the system
   keyboard.
3. `ChatPanel` over `MessageLog`: styles, filter, focus, unread.
4. Tests and snapshots; the widget's page in the docs.

## Acceptance criteria

- [ ] "follow me, the door is left!" is typed, kept and submitted whole.
      At a cap of 200 a 201st typed character is not taken, and a paste
      that would pass the cap is refused whole.
- [ ] With Hello, Grid's keymap, "add a zebra" is typed whole: no letter
      or space moves the caret back, submits or cancels.
- [ ] `text_line.rs` has no caret, delete or scrolling code of its own.
- [ ] On a platform without keys, Confirm opens the system keyboard and
      its answer becomes the line.
- [ ] A chat line whose text is `{from}` or a text key's name shows as
      typed, not formatted.
- [ ] While the panel is open, a screen's movement action is not taken;
      cancelling the line closes it.
- [ ] `cargo shuyi check-keys` passes for the widgets' hints.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `widgets/text_line/tests.rs`, `widgets/chat_panel/tests.rs`.
- Property (proptest): random typed text and actions never panic and
  never pass the cap.
- Snapshot: `frame-png` of the panel open with each style, and closed
  with an unread count.

## Completion notes
