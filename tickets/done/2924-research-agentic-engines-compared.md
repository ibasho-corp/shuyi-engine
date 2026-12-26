---
id: "2924"
title: "Research: the agentic game engines compared (Arcane, Wanaka, Vitric, ForgeAX, VibeGame and the mainstream engines' agent tools), every gap Shuyi has ticketed, and the north star"
type: research
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: decision
completed: 2026-11-28
---

# 2924 — Research: the agentic game engines compared

## Context

Nick, 2026-11-28: "analyze other agentic game engines like wanaka and
https://github.com/jsvd/arcane and ensure we are ahead of the pack in
all areas. when uncertain if it fits in my philosophy you can ask me
ahead of time." Then: "do not assume our engine is superior in any way,
don't be a glaze bot. We want to be fully fledged, the first choice, no
trade offs." And a north star: a studio for games in one pane
(`docs/decisions.md`, 2026-11-28).

## Nick input

**Decision:** four rounds of questions in the session, recorded in
`docs/decisions.md` (2026-11-28, *parity with the other engines, the
tiers, and the north star*, and *the north star, a studio for games in
one pane*).

## Scope

**In:**
- Research the field: Arcane, Wanaka, the other agent-first engines and
  the mainstream engines' agent integrations, by five research agents.
- Map every feature against Shuyi's done and open tickets, by five more,
  each told Nick's rule (no assumed superiority).
- Design the north star with a workflow of ten agents (five research, three
  independent designs, a synthesis and an adversarial critic).
- Ask Nick the product calls, record his answers, and write, amend and
  unpark the tickets they lead to.

**Out (do not do):**
- Any code. The work is in the tickets.

## Implementation steps

1. Research and map (above); the field is in
   `docs/research/2924-agentic-engines.md`.
2. Ask Nick; record his answers.
3. File the tickets, amend the open ones, unpark what he unparked, add
   the tiers and the north star to `tickets/README.md` and
   `docs/ROADMAP.md`.

## Acceptance criteria

- [x] The field's report is in `docs/research/`.
- [x] Nick's answers are in `docs/decisions.md`, in his words.
- [x] Every gap found has a ticket or an amendment, and
      `cargo xtask ticket-lint` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None (research and tickets).

## Completion notes

Ten agents studied the field, five mapped it against our tickets, and a
workflow of ten more designed the north star. Nick answered the product
calls in the session. What changed:

**The tiers** (`tickets/README.md`, *Tiers*): every ticket this PR wrote
or unparked has a `tier:` line; 3563 gives one to every other open ticket
and makes the lint require it.

**Unparked to tier 2 (181 tickets):** 1119–1128, 1140–1141, 1143,
1145–1147, 2103–2106, 2118–2124, 2134, 2139, 2146, 2157–2160, 2205–2206,
2216, 2231–2232, 2274, 2317–2320, 2322–2324, 2326–2328, 2331, 2359–2364,
2366, 2369–2370, 2373, 2376, 2381–2382, 2385–2387, 2404, 2406, 2529,
2549–2551, 2604–2605, 2701–2738, 2740–2772, 2774–2775, 2784, 2793–2796,
3035, 3057–3058, 3101–3112, 3115–3123, 3236–3237, 3325, 3343. The 130 of
them with effort `high` or above and no estimate are listed in
`tools/unestimated-tickets.txt`: they were written while parked, which
the estimate rule lets off, and the session that works one estimates it.

**New tickets (79):**

- *How an agent sees and drives a game:* 3467 (answers only what is new,
  MVP), 3468 (frame_png crop, cap, unchanged, boxes), 3469 (wait until,
  expect, watch), 3470 (scene `--query`), 3471 (the tool list's size and
  access, MVP), 3472 (holds, pointer and wheel steps), 3473 (things and
  their relations to a focus), 3474 (scene, events and sounds over the
  live link).
- *Testing and playtesting:* 2163 (shortest input to a goal in a tick
  game), 2164 (pilots and playtest for tick games), 3475 (`play.ron` and
  `shuyi verify`), 3476 (`shuyi solve`), 3477 (winning records that must
  still win), 3478 (perturbed wins), 3479 (`shuyi monkey`), 3480 (`run
  --trace`), 3481 (playtest against a baseline), 3482 (what no try
  reached), 3483 (frame lint), 3484 (`shuyi test`), 3485 (the playtest
  agent skill), 3561 (a game's weekly long run).
- *Agent workflow:* 3486 (a check after every edit, the MCP entry, a docs
  agent), 3487 (common mistakes from agent runs), 3488 (a design file, a
  finish line and a repair loop), 3489 (an evolve skill), 3490 (tool
  access tiers), 3491 (`shuyi merge-file`), 3492 (several agents on one
  game), 3497 (`shuyi feedback`, a person's local report), 3498 (a Rhai
  rules template, measured), 3562 (one-command install and prebuilt
  binaries, MVP), 3563 (every open ticket has a tier, MVP).
- *Art, sound and content:* 2299 (sprite recipes), 2300 (placeholder art),
  3801 (fit pictures to the palette), 3802 (tunes as text), 3493 (store
  art from real frames), 3494 (an art sheet), 3495 (a CC0 picker), 2922
  (research: generative models compared, for Nick's decision), 2165
  (wave function collapse with constraints).
- *Runtime and shipping:* 3276 (save slots and autosave), 3277 (floating
  text), 3278 (2D global illumination), 3357 (`shuyi publish` to the
  developer's own itch.io or Pages), 3496 (remix with `shuyi new
  --from`).
- *The engine's own ticket tools:* 3564 (reserved ids, MVP), 3565 (the
  ADR index merges by union, MVP), 3566 (cycles), 3567 (footprints, MVP),
  3568 (conflicts, MVP), 3569 (ready `--parallel`), 3570 (doubts), 3571
  (the weekly conflict report), 3572 (claims), 3573 (a progress note).
- *The studio for games (tier 2, harnesses first):* 2923 (the
  architecture), 3701–3717 and 3719–3720 (the planner, live state, the
  merge queue, status, context packs, the conductor, a game's items,
  design, footprints, questions, clips, validators, taste memory, the
  long-horizon eval, a game's conductor, stacked items), 3721 (harness
  plugins and mods). *Tier 3:* 3718 (Shuyi Studio, the app; parked).

**Amended open tickets (47):** 2005 (waits for 3467, 3471 and 3562),
2099, 2110, 2119, 2142, 2223, 2287, 2336, 2337, 2340, 2351, 2353, 2356,
2357, 2384, 2407, 2525, 2527, 2572, 2578, 2580, 2583, 2776, 2786, 2843,
2855, 2856, 2864, 3009, 3052, 3204, 3354, 3410, 3414, 3415, 3416, 3432
(every row published), 3433, 3434, 3437, 3439, 3446, 3447, 3459, 3513,
3514, 3516, 3526: each with the scope another engine showed it missing,
or the other side of a new ticket's either-order clause.

**Blocks:** `37xx` (tools, continued) and `38xx` (assets, continued) are
new, since `34xx` and `22xx` filled up.

**Not ticketed, by Nick's answers:** a rules-as-data layer (no); any
hosting, gallery or service of ours (no); telemetry of any kind (no);
paid model runs for users (no).

Size: 1800 counted lines, the research report is one document of the
field (about 1,300 lines), and the decisions and roadmap entries belong
with the tickets they rule; the tickets themselves are counted apart.

Book: no chapter changes; the book follows the tickets when they land.

Skills: no skill changes; the tickets that change the skill pack say so.

Follow-ups: 2163, 2164, 2165, 2299, 2300, 2922, 2923, 3276, 3277, 3278,
3357, 3467, 3468, 3469, 3470, 3471, 3472, 3473, 3474, 3475, 3476, 3477,
3478, 3479, 3480, 3481, 3482, 3483, 3484, 3485, 3486, 3487, 3488, 3489,
3490, 3491, 3492, 3493, 3494, 3495, 3496, 3497, 3498, 3561, 3562, 3563,
3564, 3565, 3566, 3567, 3568, 3569, 3570, 3571, 3572, 3573, 3701, 3702,
3703, 3704, 3705, 3706, 3707, 3708, 3709, 3710, 3711, 3712, 3713, 3714,
3715, 3716, 3717, 3718, 3719, 3720, 3721, 3801, 3802.
