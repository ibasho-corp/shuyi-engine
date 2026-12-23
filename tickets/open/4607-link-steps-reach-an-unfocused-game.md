---
id: "4607"
title: "Steps played over the live link reach a game that pauses without focus, and each looks its action up as it plays"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/platform/src/link.rs", "crates/platform/src/link/tests.rs", "crates/app/src/lib.rs", "crates/app/src/backend.rs", "crates/app/src/page_link.rs", "crates/cli/src/contract/attach.rs"]
---

# 4607 — Link steps reach an unfocused game

## Context

Found by the audit of 2026-12-22, by reading the code; not seen on a
running build. Both faults are in `Server::input`
(`crates/platform/src/link.rs`), and in both a script over the link does
something else than the same script headless.

**Steps are dropped and answered as played.** A game may pause while its
window has no focus (`Background::KEEP_RUNNING.paused()`: Snake, Trails, and
the book's saves-and-settings chapter). `Server::input` holds a play back
while the game loads or is suspended, and never asks `App::is_paused`. It
takes one planned frame off the play each time. `App::run`'s paused arm
(`crates/platform/src/app.rs`) drains the input, link input included, and
doesn't run the game. So the play ends with `Played { frames: N }` and both
`waited_…` flags false, and nothing moved. While an agent works, the focus is
in its terminal or editor, so on these games that is the usual case.
`limits_of` (`crates/cli/src/contract/attach.rs`) says nothing of it.

**An action is looked up too early.** `Server::input` plans the whole play
with the keymap at its start. The Harness looks each action up as its step
plays (`Script::try_play_each`), since a step before it may have picked
another layout. Over the link, `keys` that pick a layout and then `act
Confirm` press the old layout's key. This needs a rare script, and is fixed
here because the same function is rewritten.

2521 wrote the server and tested its waits for a load and a suspend;
`link/tests.rs` checks an unfocused build's status alone, and plays nothing
on it.

## Nick input

None.

## Scope

**In:**
- **A play wakes a paused game.** Waiting, as for a suspend, would hang the
  agent, which can't click the window.
  - `Server::wants_focus(&self, app: &App<G>) -> bool`: a play has frames
    left and `app.is_paused()`. It is asked before every frame, not only at
    the play's start: a person may click away in the middle.
  - `LinkEnd` gains the same, for the listener and the page. The loop in
    `crates/app/src/lib.rs` asks it after `before_frame`, and
    `Macroquad::give_focus` puts one `SystemEvent::FocusGained` in the held
    system events, which `App::frame` reads before the input. The event goes
    the way a real one goes, so a session record holds it.
  - No `FocusLost` follows: `pause_on_focus_lost` would open the pause menu
    after every step. The game runs on until its window really gains and
    loses the focus again. The docs say so.
- **A frame the pause swallowed is given again.** When the focus is lost in
  the very frame an input was given, `after_frame` finds `app.is_paused()`,
  puts that planned frame back at the front and doesn't count it.
- **The answer says it.** `link::Played` gains `woke: bool` and
  `link::VERSION` rises, since the wire refuses unknown fields. `limits_of`
  adds: "the window had no focus, and the game pauses without it: the steps
  gave it the focus. A pause menu it opened may be on top."
- **Steps are planned one at a time.** `Play` keeps the steps left and the
  frames of the current one, planned with the keymap of that moment. An
  action that can't be pressed ends the play with its step's number after
  the steps before it played, as headless. `Request::Play`'s doc and
  `check_play`'s say so.
- An ADR amending ADR-0047 §7 (when an action is looked up; the focus).
- `docs/contract.md` (*Attaching to a running build*) and
  `docs/platform-backends.md` (what a backend with a link does).

**Out (do not do):**
- Focusing the operating system's window.
- The attached `step` answering `focused` and `suspended` (3788 does it).
- Which steps the link refuses (2556 does it).
- Reading an attached answer from one frame (4544 does it).

## Implementation steps

1. Write the failing test: `App::set_background` with the pause policy, a
   pushed `FocusLost`, and a play of `f`.
2. Plan step by step; run `any_script_plays_over_the_server_as_on_the_harness`.
   In `act_presses_an_actions_key_or_its_button_and_names_one_it_cant`, the
   end of the test expects that nothing played: change it on purpose, to
   what the Harness does with the same steps.
3. `wants_focus`, the frame put back, `woke`, `VERSION`.
4. The loop, `Macroquad::give_focus`, the listener and `page_link.rs`.
5. The limit, the ADR and the docs.

## Acceptance criteria

- [ ] An unfocused build with the pause policy plays `f` to the screens and
      the frame's text the Harness gives, and `woke` is true.
- [ ] The focus lost on any one frame of a 10-step play loses no step (a test
      loses it at each frame in turn).
- [ ] A session record of such a run plays back with no differing frame.
- [ ] A build that keeps running without focus, or has it, gets no
      `FocusGained`, and `woke` is false.
- [ ] A script that picks another layout and then acts ends as the Harness's.
- [ ] Snake's debug build, attached with its window in the background, moves
      when stepped: `attach`'s answer before and after is in the notes.
- [ ] The notes have a `Behaviour:` line, and `cargo xtask api` finds
      additions only.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- **Guard:** the property test that any script plays over the server as on
  the Harness also draws a layout switch and a frame on which the focus is
  lost, on a game with the pause policy.
- Unit: `limits_of` with `woke`.

## Completion notes
