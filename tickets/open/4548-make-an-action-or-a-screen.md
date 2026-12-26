---
id: "4548"
title: "One command adds an action or a screen to a game in every file that must name it, or changes nothing"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4546"]
nick_input: none
completed:
touches: ["crates/cli/src/contract.rs", "crates/cli/src/mcp.rs", "skills/shuyi-screen/**", "skills/shuyi-input/**", "docs/contract.md"]
---

# 4548 — One command adds an action or a screen

## Context

Found by the audit of 2026-12-22, by reading the code and the skills'
worked examples.

`shuyi add` turns on engine modules and nothing else
(`crates/cli/src/contract/add.rs`). The two things a game adds most often
are done by hand, in several files that must agree:

- **An action.** A new game plays with the engine's six
  (`pub use shuyi::prelude::UiAction as Action`, written by
  `crates/cli/src/template/stages.rs:213`). Its first own action needs
  that line replaced by `shuyi::action_set!`, an entry in each layout's
  `keys`, in `pad` and in each table of `targets` (a table that lacks an
  action fails `check`, `crates/assets/src/keymap.rs:1452`), and a label
  in `en.ron`. The macro labels the six moves too, so the Key bindings
  screen then needs their texts as well: a missing one panics in a debug
  build.
- **A screen.** The `shuyi-screen` example takes 2 new files and 9 edits.
  A command could do about 6 of those 11 steps: the two files, the `pub
  mod` line, the entry in `screens`, the texts and `shuyi.ron`'s
  `check_text`. The rest open the screen from the title. A screen left off
  `screens` is silent: `check --target` never sees it.

An agent can batch edits, and 4546 makes the data files one call. So what
this command saves is an estimate, and step 1 measures it before any code.

## Nick input

None.

## Scope

**In:**
- **`shuyi make action <Name> [--key <chord>] [--button <button>]
  [--repeat] [--optional] [--label <words>]`.**
  - It makes the game's `action_set!`, or adds a line to the one
    `stages::Action` names (a door's, in `stages/door.rs`).
  - It adds the action to every table that must list it, with `[]` where
    no key or button was given, and says which those are.
  - It adds the label, and each of the six moves' labels `en.ron` lacks.
- **`shuyi make screen <name> [--overlay]`.** It writes the screen (view,
  skin, text by key) and its Harness test, adds `pub mod`, the entry in
  `screens` and the texts, and adds `check_text` to `shuyi.ron` if it is
  missing. The answer gives the line that opens the screen, for the agent
  to place. The screen's source is one file, shared with
  `skills/shuyi-screen/example/`, written over `stages::Action`.
- **Rust is only inserted into, at a place found by reading the file**
  (`rust_lines.rs` reads a game's Rust already). When the place isn't
  there (a set written by hand, a `lib.rs` of another shape), the command
  refuses, writes nothing and answers the lines to add.
- **All or none**, through 4546's plan and commit. The answer lists each
  file it made and each it changed. It has no undo of its own: `patch`'s
  ops can't name a place in a Rust file, and git has the old ones. A name
  that is taken is refused, and so is one that isn't `UpperCamelCase` for
  an action or `snake_case` for a screen.
- One contract operation with a `what` field, so it is one MCP tool. It
  fits under `TOOLS_LIST_BUDGET`, which only goes down.
- The `shuyi-input` and `shuyi-screen` skills start with the command and
  keep the long way below it. The screen example shrinks to the command
  and the title's own change.

**Out (do not do):**
- `make text`: one `patch` op does it.
- Opening the new screen from another one, and what the action does.
- `shuyi add <word>` for this: its words are modules, and 2756 plans one
  called `shuyi-action`.
- A rules crate (3746 does it), a module (2552 does it), a stage.
- The engine's own English for the six moves (2351 does it).
- Editing a set that implements `ActionSet` by hand.

**Estimated size:** about 1,150 lines (code 500, tests 450, docs 200).

**Split:** past 900 lines, split off `make screen` into a new ticket.

## Implementation steps

1. **The proof, before any code.** In a scratch folder, make a `blank`
   game, a `grid` game and one with two stages and a door. In each, add an
   `Undo` action and an `about` screen the best way there is after 4546
   (batched edits, one `patch` of a set), and count the tool calls and the
   lines written. Put the table in this ticket. If the command would save
   fewer than 3 calls an action and fewer than 4 a screen, stop: put the
   shortest way you found into the two skills instead, and close the
   ticket with the numbers.
2. The Rust side as pure functions of a text (`with_action`,
   `with_screen`), giving the new text or why not, laid out as rustfmt
   lays it out.
3. The keymap and the texts as 4546's edits: `/layouts/<n>/keys/<Name>`,
   `/pad/<Name>`, `/targets/<id>/<Name>`, `/key_bindings.action.<name>`.
4. The operation, its schemas, its `versions.json` line, its MCP tool and
   its usage.
5. The skills, `docs/contract.md`, the template's `AGENTS.md` (*Looking
   things up*), and a step in CI's `templates` job.

## Acceptance criteria

- [ ] Step 1's table is in the ticket.
- [ ] In CI's `templates` job, on the three games above, `make action` and
      `make screen` with no edit by hand pass fmt, clippy, the tests,
      `check --target all` and `lint`.
- [ ] After `make action Undo` the Key bindings screen opens and shows a
      label for each of the seven actions.
- [ ] On a game whose action set is written by hand the command refuses,
      every file is byte for byte as it was, and the answer has the lines
      to add.
- [ ] When one of the writes is made to fail, every file has its old bytes
      and no new file is left. A good answer lists every file touched.
- [ ] A keymap with two layouts and a `targets` table gets the action in
      each.
- [ ] `TOOLS_LIST_BUDGET` isn't raised.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `with_action` on the alias, on a set of one line and of several,
  with comments and with `optional` lines; `with_screen` on the template's
  `lib.rs` and on one reshaped by its author.
- Integration: the command on games made in a test (`shuyi new`), its
  refusals, and a write that fails.
- The two skills' worked examples (`cargo xtask skill-examples`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
