---
id: "2922"
title: "Parked: Research: model-made sprites, tiles, music and voices for an agent's game: which models a game may ship output of, local or hosted, cost, determinism, and a plan for an opt-in bridge outside the engine"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: blocked
blocked_by: []
nick_input: decision
completed:
---

# 2922 — Research: model-made art, music and voices

> **Parked** (Nick, 2026-12-14, [decision](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)): voices come from Qwen3-TTS (4006), which he already uses for Visions of Shuyi; the engine pursues no image or music models. Sprites, meshes and music come from deterministic methods (2299, 4007, 4008, 3827). Until Nick unparks it; whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

Shuyi has no generative pipeline, and its competitors do:

- **Wanaka** generates characters with rigs (Tripo), voices (ElevenLabs), music, UI and VFX, billed in credits.
- **Unity's** Sprite, Sound and Animation Generators tag every asset as AI-made.
- **Arcane** has a local asset-gen MCP with three tools: a sprite, a tileset, an animation sheet. Its backends are Draw Things, ComfyUI with Flux schnell, and DiffusionKit, and it extracts the palette.
- **VibeGame** and the **Phaser Game Agent** generate art.

The game itself uses a voice tool that makes voices from reference clips
(game ticket 0721; engine 2250, done, describes its cast). So until this
gap closes, an agent's Shuyi game looks and sounds worse than theirs
(`docs/research/2924-agentic-engines.md`).

Several rules clash, and only Nick can settle them:

- rule 7 says no dependency or asset "that costs money", and nothing non-commercial;
- model licenses vary: some are permissive, some restrict use, and some are non-commercial;
- generated output may not be protected by copyright (2847's sources);
- at least one bought pack's terms forbid use with generative AI (2901);
- Nick's demo-defence track (2026-10-31) exists because of AI imitation.

## Nick input

**Decision**, at the end, with the report's numbers (the `ask-nick` skill). Nick asked on 2026-11-28 for "a ticket to compare options" before he decides, so the report compares, and he picks:
1. whether Shuyi helps an agent use AI models for art, music and voices at all: no; an opt-in bridge in a repository of its own whose models' licenses allow a paid game; or that bridge with paid hosted services as a backend the developer picks;
2. whether the engine's own examples, templates and presets may hold AI-made files;
3. what a game's notices and store disclosures say about AI-made files by default (2223's `MODEL_LICENSES` and *Made with generative AI* list).

Nick's standing rules apply to every option: Shuyi runs no service and pays for nothing on a user's behalf (2026-11-28), and nothing is sent anywhere without the user's action.

## Scope

**In:**
1. **A survey, checked at the sources on the day,** of models and tools for:
   - pixel sprites and tiles;
   - painted art;
   - sound effects;
   - music;
   - voices (text to speech).

   For each one, record:
   - its license, for the weights and for the output, from the license text;
   - whether a paid game may ship its output;
   - whether it runs locally on Windows with the GNU toolchain, and on Linux, and with which GPU;
   - the size of the weights;
   - the time per asset;
   - whether a fixed seed gives the same file twice, on one machine and across machines;
   - what a hosted API costs per asset.
2. **A trial on our own content only:** the 2300 presets' subjects ("a 16 × 16 coin", "a slime"), the six 3802 tune moods, and three lines of the tutorial's text as voice. Each output goes through 3801's `palette fit` and 3494's `art-sheet` if they are done. Pictures go in the report next to the recipe-made versions.
3. **A design** for an opt-in bridge that lives **outside the engine**, in a separate repository as 2901's frame does:
   - an MCP server or `shuyi` plugin that calls a backend the developer installs;
   - outputs written as normal files with `Origin::Generated` credits (2223's amendment);
   - prompts kept beside the files, and a "regenerate" step;
   - no network call by the engine.
4. **A report**, `docs/research/generative-assets.md`, with the tables, a recommendation per asset type, and the risks. If the answer is go, the tickets of the bridge.

**Out (do not do):**
- Building the bridge; any key or account; any paid call beyond a free tier the report names; bought art or the game's art (rule 4; 2901's hard rule); shipping model output in the engine's repository.

## Implementation steps

1. Survey and license table, each license with its link.
2. Trials, with scripts in `xtask` (not shipped), the outputs kept out of git except the report's pictures of our own subjects.
3. Report; ask Nick Q1–Q3; record the answers; write the bridge's tickets if go.

## Acceptance criteria

- [ ] Every model in the table has its license text's link and a yes/no for "a paid game may ship its output".
- [ ] Determinism is measured, not assumed, for each local model tried.
- [ ] No bought art and no game content were used (list the inputs).
- [ ] Nick's answers are in `docs/decisions.md`; if go, the tickets exist.

## Tests required

None (research). Trial scripts in `xtask` with a smoke test that runs without a model (a stub backend).

## Completion notes
