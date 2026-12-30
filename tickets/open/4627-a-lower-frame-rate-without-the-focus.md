---
id: "4627"
title: "A game shows fewer frames while its window hasn't the focus"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: ["4167"]
nick_input: none
completed:
---

# 4627 — A game shows fewer frames while its window hasn't the focus

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "No
   lower frame rate while the window has no focus"). An idle game is left
   open beside other work all day. It works around it: it previews a cap of
   30 on `FocusLost` and gives the player's back on `FocusGained`, so it
   doesn't wait.
2. **The job:** a game left open behind another window goes on, with less
   heat and noise.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `GameSettings::BACKGROUND`
   ([ADR-0077](../../docs/adr/0077-a-background-policy-in-the-games-settings-paused-or-muted-without-focus-applied-by-app.md))
   says whether a game pauses or mutes without the focus. It can't say how
   many frames it shows. A paused game draws 60 a second too.
5. **An example from another genre:** a turn game waiting for its player, a
   management game whose day runs on behind a browser.

The plan was the first half of 3043's *The second ticket*, moved here. The
other half, the player's *Mute in background* row, stays there.

**From 4167 (done):** the web's pacer is behind `shuyi_frame_due`
(`crates/app/src/pacing/web.rs`), and the path of skipped frames is gone.
Both platforms ask one pacer.

## Nick input

None.

## Scope

**In:**
- `Background` (`crates/ui/src/settings.rs`, `#[non_exhaustive]`) gains
  `frame_cap: Option<FrameCap>` and a const `with_frame_cap(self, cap)`.
  `None`, the default, is today's behaviour. Additive.
- While `App::is_focused()` is false, the pacer applies the lower of the
  player's cap and this one (`Off` counts as no limit). On the web that is
  a visible page without the focus, through `shuyi_frame_due`: a hidden tab
  runs no frames.
- The cap's request serial doesn't move, so a game that waits for its own
  request isn't told of another. `Pacing` reports the cap applied and
  gains `background: bool`, read with a default so an older session record
  still loads.
- With the focus back, the next frame is due at once.
- The engine's `impl GameSettings for ()` sets 30, so a game on the short
  path gets it with no line of its own; a template with settings of its own
  sets the same.
- A `Behaviour:` line: a game on the short path shows 30 frames a second
  without the focus.
- ADR-0077 is amended. `docs/platform-backends.md` (*The frame cap*) and
  the book's `saves-and-settings.md` say it.

**Either order with 3345** (a resting game slows): if 3345 is done, the
lowest of the player's cap, this one and the rest rate holds, with a test
of the three; if not, nothing to do (3345 adds the rest rate as a third).

**Out (do not do):**
- The player's *Mute in background* row (3043's *The second ticket*).
- A row for the player to set the background's rate.
- Fewer simulation steps: the steps follow the time, as at any cap.
- A minimized window, beyond what having no focus does.

## Implementation steps

1. Read `crates/app/src/pacing.rs` as 4167 left it, and `pace` in
   `crates/app/src/lib.rs`.
2. The field and the constructor; `Frame` or the backend's focus carries
   whether the game has the focus to the pacer.
3. The pacer takes the lower cap. Its report says `background`.
4. `()`'s and the templates' settings, the docs, the ADR.

## Acceptance criteria

- [ ] On the pacer's fake clock, a background cap of 30 and a player's cap
      of 60: without the focus frames come about 33.3 ms apart, and once it
      is back the next is due at once.
- [ ] With the player's cap at 15, 15 holds. With it `Off`, 30 holds. With
      no background cap nothing changes.
- [ ] On the web's pacer the same, for a 60 Hz and a 144 Hz display.
- [ ] A game that asked for a cap of its own sees its request `Applied`
      once, not again as the focus goes and comes.
- [ ] A session record written before the change loads and plays the same.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cap chosen over each case; the pacer, native and web; `Pacing`
  read from an older record.
- Integration (`App`, headless): focus lost and gained, with the reported
  cap.

## Progress

- Code, tests, ADR-0285 and docs written; next: gates, checks, archive, PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
