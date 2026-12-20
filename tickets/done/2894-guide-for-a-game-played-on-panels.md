---
id: "2894"
title: "A game played on panels, with no stage or map (an idle or management game), gets a direction: a kind answer in the catalog and a guide that says what starts it and what to use"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 2894 — A direction for a game played on panels

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone on pages of panels, lists and cards, made with
   `shuyi new --template blank`. Its sessions found no guide for such a
   game and pieced its plan from the widget tickets. The request is this
   engine ticket.
2. **The job:** someone starting a game that is all menus, panels and
   numbers (no board, no map, no stage) finds, in one page, which
   `shuyi new` answers start it, which kits and widgets it uses, which
   parts look related but aren't for it, and which example to read.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `docs/guides/README.md` holds one guide per
   direction, each answering the catalog's concerns
   (`docs/modules.ron`). The `kind` concern's answers are tactics, RTS,
   visual novel, mystery, roguelike, dungeon crawler, party RPG and
   action RPG: none for a game played on panels. The `blank` short name
   (`templates/shuyi-default/template.ron`, "One screen, ready for the
   rest: no perspective, so no stage") starts one, but no guide says so.
   2794 plans the idle kit (`BigNum`, time away, an example) and its Out
   leaves "an idle template part" (3614). The widgets such a game needs
   are tickets of their own: 2329 and 3266 (layout), 3234 (toggle,
   slider, choice, scroll panel, tabs, tooltip), 4130 (button and card),
   4131 (slot grid), 4132 (pages in a persistent frame), 4133 (pop-up
   menu), 4135 (scroll bar), 4102 (toasts), 3277 (floating text), 4129
   (numbers and durations), 2432 and 4134 (a game played with the
   pointer alone).
5. **An example from another genre:** a management sim, a trading game,
   a deck builder's collection screens, a cookie clicker.

## Nick input

None.

## Open questions

- Q1 [technical] What is the answer's id and name? | default: `idle`, "idle or management, played on panels" | settled by agent: Scope, *Settled when written*
- Q2 [technical] Which status does it get? | default: `planned`, its tickets 3614 and 2794 | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- A `kind` answer in `docs/modules.ron`: `(id: "idle", name: "idle or
  management, played on panels", by: "default", status: planned,
  tickets: ["3614", "2794"])`, and the catalog `docs/modules.md`
  regenerated as the file says.
- A planned guide, `docs/guides/idle.md`, in the README's shape
  (*Covers* `kind/idle`, *Status*, *Tickets*), and its line in
  `docs/guides/README.md`'s *Planned, by kind of game*. Its *Until
  then*: start with `cargo shuyi new <dir> --template blank`, keep the
  rules in a crate of their own on the turn path (one command a step,
  time away as one command, 2794), and the list of widget tickets above
  with what to do meanwhile (a game's own painter and hits); what not
  to use (the grid stage, `TickSim`'s real-time stages, the parked
  `shuyi-rpg`).
- The `shuyi-new-game` skill names the guide for a game with no stage.

- **Settled when written:**
  - The answer is a `kind`, not a `perspective`: a game played on
    panels has no perspective, as `blank` already says, and `kind` is
    the concern whose answers may share a game (`pick: Many`).
  - It is `planned` until 3614's template part makes `--kind idle`
    write a game; meanwhile the wizard offers it as coming, as it does
    the other planned answers (`crates/cli/src/contract/new/wizard.rs`,
    about line 303).

**Out (do not do):**
- The template part that `--kind idle` writes: 3614.
- The idle kit itself: 2794.
- Any widget: their tickets above.

**Estimated size:** about 250 lines (docs 200, data and tests 50).

## Implementation steps

1. Read `docs/guides/README.md`, two planned guides
   (`docs/guides/visual-novel.md`, `docs/guides/roguelike.md`),
   `docs/modules.ron`'s comments and `docs/templates.md`'s *The
   wizard's questions*.
2. Add the answer, regenerate the catalog, write the guide and its
   README line, update the skill.

## Acceptance criteria

- [x] `cargo shuyi modules` lists `kind/idle` as planned with its tickets.
- [x] `docs/guides/idle.md` exists in the guides' shape, and the README lists it.
- [x] `cargo xtask check-docs` and `check-links` pass.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The catalog's own checks (`shuyi modules`, `check-docs`) on the new
  answer.

## Completion notes

- `docs/modules.ron` has `kind/idle`, "idle or management, played on
  panels", by the default engine, `planned`, tickets 3614 and 2794.
- `docs/guides/idle.md` is the planned guide: what starts such a game
  today (`--template blank`), the rules on the turn path with the time
  away as one command, the widget tickets with what a screen does until
  each lands, what not to use, and the example to read. The guides'
  README lists it and names the kind under *Choosing a direction*.
- `docs/modules.md`'s *Kind of game* says in a sentence that this kind
  is planned as a kit and a template part: it is no module, so it has
  no row. The page is written by hand, so nothing was regenerated.
- The `shuyi-new-game` skill names the guide for a game with no stage.

Deviations:

- **The wizard's tests changed** (`crates/cli/src/contract/new/`, three
  test files, about 15 lines), which the ticket's scope did not list.
  `kind` had one answer ready or planned (`tactics`), so `shuyi new`
  did not ask it. With `idle` planned it has two, and the wizard asks
  "What kind of game is it?" after online play, with `tactics` to pick
  and `idle` listed as coming, as it already does for scripted rules.
  Seven tests scripted the old list of questions; each now answers the
  new one. No code outside tests changed.
- The catalog page was not regenerated: it has no generator.

Behaviour: shuyi-cli: `shuyi new` in a terminal asks one more question, "What kind of game is it?", after online play; `tactics` is its default and its one choice, and `idle` is listed as planned with its tickets. `--no-input`, the flags and the games written are unchanged; `--kind idle` fails, naming its status and tickets. `shuyi new --questions --json` lists `kind` as asked, where it was skipped, and `shuyi modules` lists `kind/idle`.

Book: none, no public API changed; the book's *Guides* section is copied from `docs/guides/` by `cargo xtask site-data`, so the new guide joins it there.
Skills: `skills/shuyi-new-game/SKILL.md` names the guide.
Coordinated: 4239 (its PR #1083 moves the guides' check from `check-modules` to `check-guides`; whichever lands second runs the other's command, no shared file)
Follow-ups: none
