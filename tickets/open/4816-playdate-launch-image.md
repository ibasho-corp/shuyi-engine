---
id: "4816"
title: "A Playdate export ships the game's launch image, beside its card and icon"
type: feature
milestone: "Engine: Playdate"
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4816 — A Playdate export ships the game's launch image, beside its card and icon

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.2): the Playdate ships later than the releases lined up so far. A game asks for this ticket (game#1052), and the request was questioned (D-2026-12-30.5).

## Context

A request from a game on the engine.

1. **The game ticket:** game#1052. It is not a blocker of this one.
2. **The job in one sentence:** the Playdate shows the game's own picture
   while it loads, not an empty screen.
3. **No friction review:** a missing feature.
4. **The generic shape:** `shuyi.ron`'s `app` part names the launcher's
   icon and card (`playdate_icon`, `playdate_card`), and the export writes
   both (`launcher_images`, `crates/cli/src/export/playdate.rs`). The SDK's
   documentation (*Inside Playdate*, `imagePath`, read on 2026-12-28) has
   a third, `launchImage.png` in the same folder: 400 × 240, with no
   transparency, shown while the game loads. It says every game should
   have one.
5. **An example from another genre:** every Playdate game.

## Nick input

None.

## Scope

**In:**
- `AppPart::playdate_launch: Option<String>`: a 400 × 240 black and white
  PNG, written into the package as `launchImage.png`.
- `shuyi check` refuses one of another size, as it does the card's, and
  one with a pixel that isn't opaque.
- **None named: none written,** as today. No picture is made from the
  icon: a blown-up icon over a whole screen looks broken.
- `imagePath` is written when any of the three images is there.
- `docs/targets/playdate.md` and the `shuyi-ship` skill.
- Additive: an optional field, `None` in `AppPart::new`. No dependency.
  The game's PR that moves the pin follows this one.

**Out (do not do):**
- Moving launch pictures (`launchImages/`), a pressed card or icon, a
  picture for the list view, a launch sound and wrapping paper.
- Holding the image until the game's first frame: the system does that.

## Implementation steps

1. The field and its check, in the list with the other two
   (`crates/cli/src/app_info.rs`).
2. `launcher_images` and the package's list of files.
3. Look at it once in the Simulator, if the SDK is on the machine; if not,
   say so in the completion notes.

## Acceptance criteria

- [ ] An export with the field holds `launcher/launchImage.pdi`, and `pdxinfo` has `imagePath`.
- [ ] A 400 × 239 picture and one with a clear pixel are each refused by `check`, naming `app.playdate_launch`.
- [ ] An export without the field holds the same files as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the check's two refusals, and the images by file name.
- Integration: the package's list of files, with and without the field.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
