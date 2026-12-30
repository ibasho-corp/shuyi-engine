---
id: "4627"
title: "A game shows fewer frames while its window hasn't the focus"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["4167"]
nick_input: none
completed: 2026-12-30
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

- [x] On the pacer's fake clock, a background cap of 30 and a player's cap
      of 60: without the focus frames come about 33.3 ms apart, and once it
      is back the next is due at once.
- [x] With the player's cap at 15, 15 holds. With it `Off`, 30 holds. With
      no background cap nothing changes.
- [x] On the web's pacer the same, for a 60 Hz and a 144 Hz display.
- [x] A game that asked for a cap of its own sees its request `Applied`
      once, not again as the focus goes and comes.
- [x] A session record written before the change loads and plays the same.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cap chosen over each case; the pacer, native and web; `Pacing`
  read from an older record.
- Integration (`App`, headless): focus lost and gained, with the reported
  cap.

## Completion notes

- `Background::frame_cap` and `with_frame_cap`; `()` sets 30. `App` puts the
  cap in the new `Frame::background_cap` on game frames without the focus,
  and `shuyi-app`'s pacer takes the lower of it and the player's, under the
  player's serial. `Pacing::background` says when the background's cap is the
  one applied. ADR-0285 amends ADR-0077 and ADR-0050.
- `FrameCap` joins `shuyi::prelude` beside `Background`, so the policy is
  written with no path (`check-imports`). `HeadlessPlatform::background_cap`
  lets a test read the frame's field.
- No template has settings of its own, so none changed. The `snake` and
  `trails` examples set their own policy with `BasicGame::background`, which
  replaces `()`'s whole, so they keep the player's cap without the focus, as
  the scope's "a policy of its own" reads. No ticket: theirs to say.
- 3345 is not done, so there is no rest rate to combine.
- The game's `ShuyiSettings` sets `BACKGROUND` itself
  (`gh search code --repo ibasho-corp/visions-of-shuyi` for `BACKGROUND`,
  `Background::`, `Pacing`, `frame_cap`), so it sees no change; adding
  `with_frame_cap` there is its own choice.
- Not run on a real window or browser: the pacers are tested on fake clocks.

Behaviour: shuyi-ui, shuyi-platform, shuyi-app: a game whose settings are `()` with no policy of its own shows at most 30 frames a second while its window hasn't the focus
Behaviour: shuyi-ui: `Pacing` in a session record has a `background` field, which an older engine doesn't read

Skills: none, no schema, template, format or problem code changed; `shuyi-screen` names no frame rate without the focus

Follow-ups: none

Coordinated: told 3852 (`aea4123e3b6d7c3b5`), 4132 (`a61cc40a931ad39c8`) and 4162 (`a35850e4682b8677f`) before the first edit; the other open starts of the journal were not told, by the conductor's word that they have no live worker or only wait
Coordinated: 4162 (no shared piece in `settings.rs`, `app/src/lib.rs`, `basic.rs`; the second to land merges)
Coordinated: 4628 (`docs/platform-backends.md` and the book, separate paragraphs; the second to land merges)
Coordinated: 4632 (`app/src/lib.rs` and `platform/src/app.rs`, separate places; the second to land merges)
Coordinated: 4637 and 4640 (`platform-backends.md` and the book, separate paragraphs; 4637 also `app/src/lib.rs` and `platform/src/app.rs`, separate places; the second to land merges)
Coordinated: 2314 only waits: its `settings.rs` and book changes are in other places, read on its branch
