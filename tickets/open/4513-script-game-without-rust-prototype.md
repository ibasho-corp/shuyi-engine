---
id: "4513"
title: "Research: can a prebuilt program play a folder of Rhai rules and data files, so a script game needs no Rust and no first build"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2146"]
nick_input: none
completed:
---

# 4513 — Research: a script game with no Rust and no first build

## Context

Found by the audit of 2026-12-22, by two auditors, by reading the code and
the tickets.

Every way to make a game on Shuyi compiles Rust before the first frame. The
`shuyi` program knows no game: `start` and each command that runs one
launch `cargo run` on the program `shuyi.ron` names
(`crates/cli/src/mcp/child.rs:56`), and `start` refuses a project without
one (`mcp/server.rs:1913`). The planned script work keeps that. 2146 leaves
a small Rust crate of types.

What the first build costs (`docs/research/2916-code-pad.md`): 31 s on 24
cores, 44 to 65 s on CI's Linux runners, 89 to 154 s on Windows. On a
2-core Codespace the tool program took about 306 s. Before that come
rustup, and MSYS2 on Windows.

Other engines skip this step for their users: GameMaker's command line and
Phaser's hosted agent both start from an engine that is already built.

The pieces are near. `main_with(args, Some(&tools))` turns any `GameTools`
into the whole command line and the MCP host. `shuyi_script::Runtime` calls
a script with any serde value, `shuyi_script::Value` too. Nick chose Rhai
for scripted rules (2026-11-28), and refused a layer where rules are data.
Here the rules stay Rhai code.

What stands in the way, read from the code:

- `ActionSet` is a Rust enum (`Copy + 'static`, `const ALL`,
  `crates/assets/src/keymap/action_set.rs:126`), so a script can't add an
  action. `UiAction` gives a fixed few.
- `Sides::Side` must be `Copy`, and `Value` isn't.
- `Runtime` isn't `Send`, and a playtest's tries run on threads, so each
  thread needs its own.
- The script limits (1,024 list items, 256 map entries, nested ones
  counted) are sized for a view, not a whole state.
- Scripts have no luck (ADR-0093). The grid template's rules draw from
  `SimRng`.
- Screens described by data don't exist.
- `shuyi mcp` picks its server from the game's engine pin, and such a
  folder has no `Cargo.lock`.

The edit loop is not this ticket's gain: a changed script that reaches the
next `step` with no build is planned already, for a script game with a Rust
crate (*Out* names the tickets). New here are the first build and the
toolchain.

## Nick input

None for the research. A game with no Rust in it is a new kind of product.
If the prototype holds, step 5 asks Nick with `ask-nick` before any ticket
builds it.

## Scope

**In:**
- **A throwaway program**, in the scratchpad or on a branch, never merged:
  a `GameTools` over a folder that holds `shuyi.ron`, `files/stage.map`,
  `files/en.ron`, `files/keymap.ron` and `files/rules/game.rhai`.
  - Rules through 2146's `ScriptedTurnRules`, with state, command, event
    and error as `Value`, and the side as a small integer.
  - One generic stage screen that paints a `MapScene` from the state. The
    actions are `UiAction`'s.
  - The grid template's rules ported, with a seed in the state and whole
    number luck in the script.
- **Four numbers**, on Nick's PC when quiet and on a CI runner, medians of
  five:
  1. from a copied folder to the first `start` answer;
  2. from saving `game.rhai` to the `step` that shows it;
  3. `playtest --tries 100`, against the same rules in Rust, in the dev
     build a game uses;
  4. the program's size, for the desktop and as `.wasm`.
- **The end rule.** Stop, and say so, when (1) is over 3 s, (2) over 300 ms,
  or (3) more than 10 times slower than the Rust game. A whole state
  crosses serde on each `apply`, so (3) is the likely one.
- **A report**, `docs/research/<this ticket's id>-script-game-no-rust.md`:
  the numbers, what a script game can't do, how it grows into a Rust game,
  what names its engine version, and where such a program would live
  (`tools/layers.ron`: an edge from `shuyi-cli` to `shuyi-script` would make
  every Rust game's tools compile Rhai).

**Out (do not do):**
- Shipping it, a new crate, a change to `shuyi.ron` or to the template.
- The script template with its Rust crate, and its place in the benchmark:
  3498.
- A script file that reloads in a running game: 2145.
- The prebuilt MCP server for a Rust game on a release: 3581.
- Web export, custom screens and an `eject` command: named in the report,
  not built.

## Implementation steps

1. Read ADR-0093, 2146's adapters as they landed, `crates/cli/src/game.rs`,
   `basic.rs` and `mcp/host.rs`.
2. Write the program over the ported rules. It may take `mcp-host` on its
   command line, so the real MCP server can start it by a fake `Launch`.
3. Measure. Apply the end rule.
4. Write the report.
5. If it holds: ask Nick with `ask-nick` (a game kind with no Rust: yes or
   no, and before or after 1.0), then write the tickets his answer allows.
   The first is one grid stage, fixed actions, desktop and headless only.

## Acceptance criteria

- [ ] The report gives the four numbers, the machine, the revision, and how
      each was taken.
- [ ] It says plainly whether the end rule stopped it, and on which number.
- [ ] It lists each obstacle above as solved (how), or as a limit a player
      of such a game would meet.
- [ ] If it holds, the question to Nick is recorded in `docs/decisions.md`
      with his answer, and the follow-up tickets are named in the notes.
- [ ] Nothing of the prototype is on `main`: no crate, dependency or
      template file.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` passes locally.

## Tests required

- None in the repository. The prototype's own check: a replay of its
  commands gives the same state hash twice, and the numbers above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
