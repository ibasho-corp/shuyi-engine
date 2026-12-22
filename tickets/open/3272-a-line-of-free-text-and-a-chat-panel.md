---
id: "3272"
title: "A line of free text and a chat panel: a one-line entry for sentences with a length cap and the system keyboard, and chat lines over the message log with a channel per line"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2766", "2618", "2790"]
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
- **From 2346 (done):** the line takes every letter the font draws, as
  the name box does (`char::is_alphabetic` and `Ctx::font_draws`; a
  wide letter two cells, `text_width` over `Ctx::widths`), and calls
  `Ctx::takes_text` each frame it has focus, so the IME is on only
  then; its skin sets the frame's text caret
  (`GlyphBuffer::set_text_caret`) where the next letter goes.
- `grep -rnw` over `tickets/open` for `TextLine`, `ChatPanel`,
  `TextEntry`: none.

**Who uses it**: any game with chat (delve, an online board game), a
console where the player types commands, a game that asks for a
sentence (a sign's text in a building game, a note on a map: 2744's
notes on cells).

## Nick input

None.

## Scope

**In:** in `shuyi_ui::widgets`.

- **`TextLine`**, a one-line entry for free text:
  - any printable character (as the either-order clause above says),
    spaces and punctuation; a cap in characters set by the screen
    (delve: 200, 2635's);
  - a caret moved by `UiAction`s (left, right, start, end), delete
    before and after, and paste where the platform gives typed text (no
    clipboard work here);
  - longer than its rectangle, it scrolls sideways to keep the caret
    seen;
  - on a device without keys (`ctx.platform`, ADR-0060), Confirm opens
    the system keyboard (`TextAsk` with the cap) instead of typing;
  - `Submit(String)` on Confirm, `Cancelled` on Cancel; Confirm on an
    empty line is `Cancelled`, never an empty `Submit`;
  - a key never named in code (`AGENTS.md` rule 8): the actions come
    from the keymap; the hint text names keys through it.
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
    and closed by Cancel; while it is open, the screen's other actions
    are not taken (focus);
  - an unread count while closed.
- Harness tests and `frame-png` snapshots of the panel at 400 × 240.

**Out (do not do):**
- The network: the panel shows what the screen gives and hands back
  what was submitted; 2635 and 3607 send and receive.
- Speech bubbles over the world (2766's Out says so too).
- A word filter (Nick's decision; 1149 for games that want one).
- Clipboard copy and selection with the mouse (a follow-up if a game
  asks).

`ChatEntry` and `ChatStyle` are `#[non_exhaustive]`.

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

## Implementation steps

1. Read `name_entry.rs`, `system_keyboard.rs`, and 2766's
   `message_log` once it is done.
2. `TextLine`: characters, caret, scrolling, the system keyboard.
3. `ChatPanel` over `MessageLog`: styles, filter, focus, unread.
4. Tests and snapshots; the widget's page in the docs.

## Acceptance criteria

- [ ] "follow me, the door is left!" is typed, kept and submitted whole;
      a 201st character is not taken at a cap of 200.
- [ ] The caret's moves and both deletes work at the start, middle and
      end of a line longer than the rectangle, which scrolls to keep the
      caret in view.
- [ ] On a platform without keys, Confirm opens the system keyboard and
      its answer becomes the line.
- [ ] A chat line whose text is `{from}` or a text key's name shows as
      typed, not formatted.
- [ ] While the panel is open, a screen's movement action is not taken;
      Cancel closes it.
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
