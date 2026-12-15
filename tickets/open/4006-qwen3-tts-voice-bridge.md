---
id: "4006"
title: "Voices from Qwen3-TTS: an opt-in tool outside the engine makes a game's voice clips from its cast and clip plan, on the developer's machine"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4006 — Voices from Qwen3-TTS

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Nick decided on 2026-12-14 that Qwen3-TTS is good enough for voices
(he already uses it for Visions of Shuyi), and that the engine pursues
no generative image or music models
([decision](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).
2922 is parked by it.

The engine already describes a game's voices: a cast a voice tool can
use (2250) and a clip plan with each voice's script (2251). What is
missing is the tool that turns those into sound files.

Licenses (rule 7): Qwen3-TTS's code and weights are under Apache 2.0;
the session checks the model card and repository license at the
revision it pins, and records both in the ADR. The model is never a
dependency of a game or an engine crate: it runs as a separate program
on the developer's machine, installed on request, and its output is
the game's own sound files.

## Nick input

`None.`

## Scope

**In:**
- `shuyi voice make [--only <clip>]`: reads 2250's cast and 2251's
  plan, runs Qwen3-TTS as a separate process for each clip to make or
  make again, and writes the files the plan names, with a manifest of
  model revision, settings and a hash of the text, so a clip is made
  again only when its words, direction or voice change (2251's plan
  names all three).
- `shuyi voice setup`: installs the pinned model into a cache outside
  the project, only after the person (or an unattended agent's brief)
  says yes, naming the download and its size. `shuyi doctor` reports it.
- The MCP tool, marked as writing files inside the project only (3761).
- An ADR: voices come from an outside program, never linked; what is
  pinned; why output is the game's own.
- A skill section (shuyi-audio, or the voice skill 2250 wrote).

**Out (do not do):**
- Image or music models (not pursued). Hosted voice services.
- Lip sync. Voices on targets with no audio.

**Estimated size:** about 1,100 lines (code 500, tests 300, docs 300).

**Split:** past 1,000 lines, split off `shuyi voice setup` into a new ticket.

## Implementation steps

1. Pin the model and record its license (write-adr).
2. Write the runner in `crates/cli` that drives the outside process, with a fake voice program in tests.
3. Write the manifest and the make-again rule.
4. Add `setup`, the doctor line and the MCP tool.

## Acceptance criteria

- [ ] With a fake voice program, `shuyi voice make` writes exactly the clips the plan names, and a second run makes none.
- [ ] Changing one line's words, or only its direction, makes only that clip again.
- [ ] No engine crate or game depends on the model: `cargo tree` of the template shows nothing new.
- [ ] The ADR names the license and the pinned revision.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Integration tests with a fake voice program; a manifest unit test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
