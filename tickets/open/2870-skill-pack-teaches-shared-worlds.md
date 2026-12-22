---
id: "2870"
title: "The skill pack teaches shared worlds: shuyi-net's world, views, accounts and chat, run_world on shuyi-server, and a world answer in modules.ron"
type: feature
milestone: "Engine: networking"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3606", "2855", "2638"]
nick_input: none
completed:
---

# 2870 — The skill pack teaches shared worlds

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`) and the shared-world
  set: 2631 (the world), 2632 (views and `WorldClient`), 2633 (accounts),
  2634 (sign-in on the server), 2635 (chat), 2636 (`run_world`), 2637
  (files), used by delve (3603–3607). Each of those leaves its
  `Skills:` line to this ticket.
- 2855 rewrites `skills/shuyi-net/SKILL.md` for rooms and quick play and
  adds the `server` answer to `docs/modules.ron`'s `online` concern. This
  ticket adds worlds to the same skill after it, so it waits for 2855.
- An agent making a game reads the skill pack (`skills/`, ADR-0043); the
  worked examples (`skills/<skill>/example.ron`) run in CI's `skills`
  job; `cargo shuyi check-skills` checks `waits_for`; `cargo xtask
  check-modules` keeps `docs/modules.ron`, `docs/modules.md` and
  `docs/guides/README.md` in step (2855's Context has the details).
- The game (Visions of Shuyi) copies the skill pack at its pin and needs
  no change for this (no world in the game: ADR-0006 §10).

## Nick input

None.

## Scope

**In:**
- **`skills/shuyi-net/SKILL.md`**: a section *A shared world* after 2855's
  rooms, with the names that landed: when to use a world instead of
  rooms (many players, hidden state, a world that lives for weeks), the
  model (ADR of 2631), `impl WorldRules` and the `View` with
  `Patchable`, who hears an event (`Audience`), the server's
  `run_world` behind `world`, accounts and sign-in (what is kept, the two
  OAuth apps the game's owner registers), chat (channels, limits, mute
  and block, the filter hook), the files and the operator's command,
  testing over `MemoryNetwork` and the crash test's pattern, and
  keeping a server to some countries (2638) with what that can't do.
  It keeps 2855's rule "no chat, names or accounts without the owner's decision"
  and says why: a game's owner decides (Nick decided for delve, with the
  legal flag the decision records). `version` goes up a minor.
- **`skills/shuyi-net/example/world`**: a second worked example (a
  `WorldRules` of a few lines over the `blank` or `grid` template, two
  clients over `MemoryNetwork` that see each other and chat), run by
  `example.ron` as the rooms example is.
- **`docs/modules.ron`**: an answer `world` under `online` ("a shared
  world on a server: accounts, views, chat", `by: "shuyi-net"`, `ready`,
  tickets 2631–2637), and the catalog and the guides' line in step.
- **Cross-links** from `skills/shuyi-ship` (shipping a world server) and
  `skills/shuyi-test` (testing a world).

**Out (do not do):**
- The book (2871).
- Teaching delve's own rules: the skill teaches the engine's pieces;
  delve is linked as the example.

## Implementation steps

1. Read 2855's result and each world ticket's completion notes.
2. The skill's section; the worked example.
3. `modules.ron` and the catalog; cross-links.
4. `cargo shuyi check-skills`, `cargo xtask check-modules`, `cargo xtask
   skill-examples shuyi-net`.

## Acceptance criteria

- [ ] The skill names only items that exist (the skills job's checks
      pass), and its example runs in CI.
- [ ] `check-modules` passes with the `world` answer `ready`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871 writes it).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The worked example (CI's `skills` job).

## Completion notes
