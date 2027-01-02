---
id: "4590"
title: "A playtest plan adds lines of its own to the report: notes on the stage, and a table worked out from an entrant's tries"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/cli/src/game.rs", "crates/cli/src/contract/playtest.rs"]
---

# 4590 — A playtest plan prints its own lines

## Context

Found by the audit of 2026-12-22.

1. **The game ticket:** game#1207
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1207-use-the-engines-playtest-command-history-and-workflow.md`),
   the game's playtest command on the engine's. It isn't a blocker. It asks
   to "declare the old report lines as engine summary items", among them a
   table with a line for each piece, which today's items can't say.
2. **The job:** a designer reads, under each bot's line, what each piece on
   its side did, and at the top what the stage was set up with.
3. *(No friction review: a missing feature.)* The game would keep about 130
   lines of its own, the table and the header, behind the hook.
4. **The generic shape.** `Summary`
   (`crates/cli/src/contract/playtest/summary.rs:16`) has five kinds, and
   each prints one number of one measure. None gives a share of a total over
   several measures, a line per key, or a fact of the stage. `PlaytestPlan`
   (`crates/cli/src/game.rs:239`) has one `title`, which must stay one line:
   the reusable workflow finds each stage's block by it
   (`.github/workflows/playtest.yml:256-274`).
5. **Another genre:** a card game's damage by card over a hundred runs, as a
   share of the deck's; a tower defence's kills by tower.

This doesn't by itself let the game drop its private command: game#1207 also
lists a stop as soon as the verdict is sure and a queue of its own.

## Nick input

None.

## Scope

**In:**
- `PlaytestPlan` gains two public fields, both empty from `new` (the type is
  `#[non_exhaustive]`, so nothing breaks):
  - `notes: Vec<String>`: lines on the stage, printed under the title;
  - `lines: Option<PlaytestLines>`, where `pub type PlaytestLines = Box<dyn
    Fn(usize, &[Tried]) -> Vec<String> + Send + Sync>`: called once for each
    entrant that played, with its index and its tries in seed order, after
    the tries are judged. Its lines are printed under the entrant's.
- `PlaytestOutput::notes` and `Played::lines` keep them, with
  `#[serde(default)]` as the fields beside them have, so an older history
  and report still load.
- `--brief` keeps both: it drops only the lines per try.
- A line that holds a line break is split at it, and one equal to the title
  is refused with a `SH3002` naming it, so the workflow's blocks stay right.
- **From 3447 (done):** a merged report's lines are made by the plan again
  from the joined tries, never joined as text, and parts whose notes differ
  are refused with the rest of its list (`contract/playtest/merge.rs`): this
  ticket does both.
- The `shuyi-balance-bots` skill and the book's playtest section, with an
  example of a table by key.

**Out (do not do):**
- More kinds of `Summary`, or a table language in RON: a function over the
  tries is smaller and covers the next game.
- Comparing the lines with the last run's (`was`).
- A stop when the verdict is sure.
- `autobalance`'s answer.

## Implementation steps

1. The two fields, and `summarize` (`contract/playtest.rs:350`) calling the
   hook. Rename it if it no longer only sums.
2. The answer's fields, the schemas and their `versions.json` line, and
   `docs/contract.md`'s `playtest` row.
3. The printed text, where the title and the entrants are printed.
4. The fixture game (`contract/fake.rs`) gets a note and a table of two rows.
5. The skill and the book.

## Acceptance criteria

- [x] The fixture prints the note under the title and the table under its
      entrant, with and without `--brief`, and both are in the JSON.
- [x] The text is the same with `--threads 1` and with the default.
- [x] The workflow's summary script, over the fixture's report and text, makes
      one block a stage, with the note and the table inside it.
- [x] A history file and a report written before this change still load.
- [x] A plan that sets neither prints what it prints today, byte for byte.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the hook's arguments (index, tries in seed order) with a subset of
  the entrants chosen; a line equal to the title; a line with a break.
- Snapshot: the fixture's text.

## Completion notes

`PlaytestPlan` gained `notes` and `lines` (`PlaytestLines`, in
`shuyi_cli::game`), and `PlaytestOutput::notes` and `Played::lines` keep
what they gave. `summarize` is now `describe`, which calls the hook after
the tries are judged, in a run and in a merge. Splitting at line breaks and
refusing a title are in `contract/playtest/lines.rs`. A merge refuses parts
whose notes differ and makes the lines again from the joined tries.

- A line is refused when it equals the title of **any** stage of the run,
  not only its own: the workflow opens the next stage's block at its title,
  so a line saying it would break that block too.
- The entrant's lines are indented as its wrapped line is, under its first
  item.
- The fixture's note and table are opt-in (`FakePlaytest::note`), so the
  other tests' text is as it was.
- The workflow's block script was run by hand over the fixture's text with
  two stages: one block a stage, the note and the table inside. The test
  `each_stage_s_lines_are_between_its_title_and_the_next` holds what the
  script relies on.
- The contract keeps version 62: fields were only added to an answer
  (`cargo xtask contract`: no break).
- The two new answer fields put the MCP `tools/list` over its budget, so
  the `playtest` tool's description is shorter and names the game's own
  lines.
- A game's search (`gh search code`) wasn't run: nothing a plan that sets
  neither field prints has changed.

Follow-ups: none

Game: nothing to adopt, game#1207 uses `notes` and `lines` when it moves its command onto the engine's

Behaviour: shuyi-cli: `playtest`'s JSON answer and history carry `notes` and each entrant's `lines`, empty unless the plan gives them, and `--merge` refuses parts whose notes differ
