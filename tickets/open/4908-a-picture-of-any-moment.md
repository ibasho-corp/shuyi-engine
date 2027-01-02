---
id: "4908"
title: "A picture of any moment in one command: a bot plays until something happens, then `frame-png` takes the picture"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4908 — A picture of any moment in one command: a bot plays until something happens, then `frame-png` takes the picture

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

Both trials (`docs/research/first-hour.md`) lost time getting to a moment
worth looking at: dead, very large, just hit. The three.js one wrote 20 lines
by hand for it. The Shuyi one used a secret player name, and couldn't type a
name at all, since a script sends keys and not letters. In the video the
agent's own pictures reached the chat while he waited [10:28].

`frame-png`, `run` and `scene` share their options in
`crates/cli/src/basic.rs`, and pilots already play a game's rules.

## Nick input

`None.`

## Scope

**In:**
- `BasicTools::with_pilots`, and three options beside `--seed`:
  `--pilot NAME`, `--when TEXT` and `--at-most SECONDS` (120 if not given).
  `TEXT` is the start of an event's text, or a test of a scene value such as
  `"/score>=10"`.
- A script step that types text, through `Harness::type_text`
  (`crates/platform/src/harness.rs`).

**Out (do not do):**
- Playing through menus beyond pressing confirm.
- `playtest`, which already takes pilots: it refuses the new options by name.

## Implementation steps

1. `crates/cli/src/basic.rs`: `with_pilots`, taking the stage screen's type, a function from it to its `TickSim`, the pilots' names, and a function from a name and a seed to a pilot.
2. `frame_options`, same file: the three options, only when pilots are given.
3. `harness_of`, same file: press confirm at most five times until the stage is open. Then, each frame, ask the pilot, press its actions, run one frame, and stop on the first frame where `--when` holds. The command's own steps play after that.
4. If it never happens, fail, and list each event seen with its count.
5. The typing step in the script's grammar, with a name-box test.
6. `examples/snake/src/tools.rs`: give its two pilots.
7. MCP's `step` takes `pilot`, beside its `until` and `max_frames` (`crates/cli/src/mcp/server.rs`): the named pilot plays until `until` holds or `max_frames` have run. An unknown pilot is refused with the names there are.
8. `docs/contract.md` and `skills/shuyi-test/SKILL.md`: one example each. The skill also says: end each finished change with one picture of it, and look at that picture for size and emptiness first; with a reference picture, take the same moment, name five differences, fix them and look again, three rounds at most.

## Acceptance criteria

- [ ] `cargo shuyi frame-png ate.png --pilot lookahead --when Ate` writes the picture in Snake.
- [ ] The same command twice gives the same bytes.
- [ ] In Snake over MCP, `step` with `pilot: "lookahead"` and an `until` on the score is met, and the same call after `reset` gives an equal frame.
- [ ] `--when Nothing` fails and names the events that did happen.
- [ ] A script types a name into a name box.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each option, its refusals and the fail message.
- Integration: Snake's picture, taken twice.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
