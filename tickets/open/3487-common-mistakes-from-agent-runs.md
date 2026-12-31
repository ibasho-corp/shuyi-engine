---
id: "3487"
title: "Common mistakes: each recorded agent miss an entry of data, rendered into every new game's AGENTS.md and the docs search, and retired when its fix lands"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3487 — Common mistakes from agent runs

## Context

Arcane's template `AGENTS.md` has about 35 numbered "Common Mistakes", written from real
agent failures. Two of them (`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §4):
- #26: "`hud.text` uses `tint:` not `color:`";
- #27: "rgb() inside onFrame causes GC freezes".

An agent reads them before it writes code, so the same miss isn't repeated.

Shuyi records misses in several places:
- 3459 logs each name a fresh agent guessed wrong, under `evals/smoke/`;
- 3432 step 7 files a ticket per friction point;
- tickets' Contexts record failures, for example 3414's `shuyi (CONNECTION_CLOSED)` at the
  start of the 2026-11-23 audit.

None of these reaches a new game. A miss stays until its ticket lands, which may be months.
Meanwhile every agent repeats it.

The list must stay short and true. Arcane's docs went stale: they claim tools the code lacks.
So each entry cites where it was seen, and the check fails an entry whose fix has landed: it is
removed, not kept ("retire aggressively", Arcane's own rule).

## Nick input

None.

## Scope

**In:**
- **`docs/agent-mistakes.ron`**, read by `crates/xtask/src/mistakes.rs` with
  `deny_unknown_fields`. Each entry holds:
  - `id`: a kebab-case id;
  - `wrong`: what agents did, in one line;
  - `right`: what to do instead, in one or two lines, naming the item, the command or the
    file;
  - `seen`: one or more of `Log(path, line)` (a file under `evals/`) or `Ticket(id)` (a
    ticket whose Context records the failure);
  - `until`: optional. The ticket whose change removes the cause.
- **`cargo xtask check-mistakes`**, in the `tickets' checks` gate. It fails:
  - an entry with no `seen`;
  - a `Log` path or line that doesn't exist;
  - a `Ticket` or `until` id that is in neither `open/` nor `done/`;
  - an entry whose `until` ticket is in `done/`, naming the entry to remove;
  - more than 40 entries, or a rendered section over 6,000 bytes.
- **Rendering:**
  - The template's `AGENTS.md` gets a `{{engine.mistakes}}` placeholder, filled by `shuyi new`
    from the list embedded in `shuyi` at its revision (`include_str!`, as
    `site/data/how-do-i.toml` is embedded), as numbered lines `wrong → right`. `{{engine.docs}}`
    is the model (2812).
  - `cargo shuyi docs` indexes each entry as a chunk (a `HitKind` row, as ADR-0154 §7 says).
  - The site gets a generated page `learn/mistakes` and its Markdown twin (`cargo xtask llms`).
- **The first entries:**
  - **From 3459 (done):** seed from its log, `evals/smoke/91fefa9b.md`: each miss is a row of
    its *Misses* table (lines 132-139, miss N on line 131 + N), and an entry cites that row as
    `Log("evals/smoke/91fefa9b.md", <row's line>)`. The transcript's line numbers the log quotes
    are prose: the transcript isn't in the repository, so no `seen` names one. Then from tickets whose Context
    records an agent failure, found with
    `grep -rlE "agent (guessed|called|used)|CONNECTION_CLOSED|guessed" tickets/`, each cited
    as `Ticket(id)`. Write at least 8, or every one found if fewer.
  - **Either order with 3432:** if 3432 is done, its step 7 adds entries; if not, nothing to do
    (3432's amendment A5 adds them when it runs).
  - **Either order with 3489:** if 3489 is done, its report's proposed entries are added;
    if not, nothing to do (3489 writes into this file).
- **Kept current in a game:**
  - **From 2578 (done):** this ticket has `shuyi skills` (`crates/cli/src/skills/install.rs`)
    also rewrite the section between two marker comments in the game's `AGENTS.md`, and
    `skills --check` name it when it differs.
- **The budget row:**
  - **From 3513 (done):** `tools/context-budget.ron`'s `game.agents` cap counts a new
    `grid` game's `AGENTS.md` and `crates/rules/AGENTS.md`, so the rendered section
    counts in it: trim, or raise that cap with a comment saying why, to the number
    `cargo xtask check-context` prints.
- The docs map (`docs/README.md`) gets a row: the home of an agent's common mistake.

**Out (do not do):**
- Fixing the causes: each has its ticket, named in `until`.
- Mistakes from a person's sessions that aren't recorded in the repository: an entry needs a
  `seen`.

**Estimated size:** about 900 lines (code 350, tests 300, docs and data 250).

## Implementation steps

1. Write the format and `crates/xtask/src/mistakes.rs`, and add it to `gates.rs`'s `tickets'
   checks`.
2. Embed the list in `shuyi-cli`, add the placeholder to `crates/cli/src/template/compose.rs`
   (beside `engine.docs`), and add it to `templates/shuyi-default/base/AGENTS.md` under a
   heading *Common mistakes*.
3. Add a corpus function in `crates/cli/src/contract/docs/corpus.rs` and its `HitKind`, then
   the site page and its twin.
4. Seed the entries as the Scope says.
5. Update the docs map, run the `document` skill, then `run-gates`.

## Acceptance criteria

- [ ] `cargo xtask check-mistakes` fails each case listed in the Scope (a test for each).
- [ ] A new game's `AGENTS.md` lists every entry, numbered.
- [ ] `cargo shuyi docs <an entry's wrong words>` ranks that entry first.
- [ ] At least 8 entries are seeded, each with a `seen` the check accepts, or the completion
      notes say why fewer were found.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the reader and each refusal; the rendering's numbering and its byte cap.
- Integration: `shuyi new` writes the section; the docs search finds an entry.

## Completion notes

*(Filled in by the session that completes the ticket.)*
