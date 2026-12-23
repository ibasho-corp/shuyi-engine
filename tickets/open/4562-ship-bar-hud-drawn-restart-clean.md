---
id: "4562"
title: "The ship bar fails a HUD that is never drawn and a restart that keeps the last run's values"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/verify/ship.rs", "crates/cli/errors", "docs/contract.md"]
---

# 4562 — The ship bar fails a HUD never drawn and a restart that keeps old values

## Context

Found by the audit of 2026-12-22, by reading the code. Two parts of
`verify --complete` (4002, done) pass on a game that is visibly broken.

- **`hud`** (`crates/cli/src/contract/verify/ship.rs:493`) holds when each
  pointer of `ship.hud` has a value in the scene's data. It never looks at
  the frame. A game that keeps `score` in its state and draws no HUD
  passes.
- **`restart`** (`ship.rs:541`) holds when neither `win` nor `lose` holds
  after the restart steps and the title isn't on top. A new run that keeps
  the last run's score, coins or lost lives passes. That leak is a common
  restart bug.

4081 fixes the parts that only look for a name (pause, settings, credits,
audio), and leaves the HUD's visibility out by name. This ticket is the
rest of that class: parts that read the data and not what the player gets.

What a check must allow for, read from the code:

- Text drawn in cells is in the snapshot's rows of characters. Text drawn
  with the pixel font is not there: it is in the `--- overlays ---` part,
  as `over  text 8,96 30x8  fonts/ui "Score 100"`
  (`crates/ui/src/frame/snapshot.rs`). `verify::characters` keeps only the
  rows, so it can't be the source here.
- A HUD may show hearts or a bar, or a value in another form (`1:05`,
  `1,200`, `00012`).
- The end screen often hides the HUD, so only the frame in play counts.

## Nick input

None.

## Scope

**In:**
- **`hud` reads the frame in play.** For each pointer whose value is a
  number or a string, the value must be on the frame after `ship.play`: in
  the rows of characters, or in an overlay's quoted text.
  - A number matches a run of digits read as a number, so `00012` and
    `1,200` match 12 and 1200. It must stand alone: 12 doesn't match in
    `512`.
  - A string matches as text, ignoring case.
  - A failure names the pointer and the value it looked for.
- **`ship.hud` takes a second form** for a value shown some other way:
  `(at: "/scene/data/hp", shown_as: "hearts")`. The part then asks only for
  the value, as today, and its verdict carries the words, so a reader sees
  what wasn't checked. An empty `shown_as` is refused. A plain string still
  reads.
- **`restart` compares the HUD's values.** `after` (`ship.rs:588`) already
  answers the state at the run's end and after the restart. For each HUD
  pointer, with `start` its value once `ship.play` has run: when the value
  at the end differs from `start`, and the value after the restart equals
  the end's and not `start`, the part fails and names the pointer and the
  three values. A scenario with start options of its own is compared the
  same way but only warns, in a limit, since its start may differ.
- **`ship.kept`**: pointers that are meant to survive a restart (a best
  score, the level a retry goes back to). The failure's text shows the line
  to write.
- The pages of SH2205 and SH2208, `docs/contract.md`'s table, the
  `shuyi-test` and `shuyi-ship` skills, and a `Behaviour:` line for each
  verdict that can change.

**Out (do not do):**
- Whether the HUD is easy to read, or where it stands.
- The other parts' checks: 4081.
- Proof against a match by chance: a `0` elsewhere on the frame still
  passes a score of 0. The page says so.
- Reading the HUD at a scenario's end.

## Implementation steps

1. A function `texts(snapshot: &str) -> Vec<String>` beside
   `verify::characters`: the rows, then each overlay `text` line's quoted
   string, unescaped as `snapshot.rs` escapes it. Test it on a snapshot
   with both.
2. `shows(texts, value) -> bool` with the number and string rules.
3. `Ship::hud` as a list of an untagged string or the struct. `check` keeps
   refusing a pointer with no leading `/`.
4. `hud()` and `restart()`. `restart` needs `in_play`, which `bar` has.
5. Run it on Snake, Hello Grid and the grid template. Fix a guide that is
   wrong about its game; a correct game that fails means the rule is wrong.

## Acceptance criteria

- [ ] A fixture with `score` in its data and nothing drawn fails `hud` with
      `SH2205`, naming the pointer and the value.
- [ ] A fixture that draws it in cells passes, one that draws it with the
      pixel font passes, and one that draws `00012` for 12 passes.
- [ ] A fixture with 512 on the frame and 12 in the data fails.
- [ ] `shown_as: "hearts"` passes and its words are in the text and JSON
      output; `shown_as: ""` is refused.
- [ ] A fixture whose restart keeps the score fails `restart` with
      `SH2208`, naming the value at the start, at the end and after.
- [ ] The same fixture with the pointer in `ship.kept` passes. A clock that
      has moved on by then doesn't fail it.
- [ ] The examples and the grid template that pass today still do.
- [ ] **Guard:** the two broken fixtures are part of the bar's fixture of
      parts that can be faked, and each must fail on it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `texts` on rows, overlays and a string with quotes in it; `shows`
  on numbers with zeros and separators, negative numbers, strings.
- Integration: the fixtures above through the contract's fake game.

## Completion notes

*(Filled in by the session that completes the ticket.)*
