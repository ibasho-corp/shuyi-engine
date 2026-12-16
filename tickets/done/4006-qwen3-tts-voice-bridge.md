---
id: "4006"
title: "Voices from Qwen3-TTS: an opt-in tool outside the engine makes a game's voice clips from its cast and clip plan, on the developer's machine"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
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

## Open questions

- Q1 [technical] How does `shuyi`, which knows no game, get the cast and the plan, whose variants, tokens and speakers are the game's? | default: a `GameTools::voices` method gives the clips' folder, the manifest's name and the plan's wanted clips with their cast voices (`GameVoices::from_plan`); `voice make` runs in the game's tool program, as `bake` does | settled by agent: Scope, In; ADR-0228 §4
- Q2 [technical] What is the cast's settings type `S` for this tool? | default: `VoiceSettings`: a sample to copy, its words, a language (Qwen3-TTS's base model clones a voice) | settled by agent: ADR-0228 §4
- Q3 [technical] Does the tool write the game's voice manifest, which the game plays from, beside its own record? | default: yes, from the record, a variant written as its `Debug` name | settled by agent: ADR-0228 §5
- Q4 [technical] What does `--only` do to a clip that is up to date, and to clips the plan no longer wants? | default: makes it again (a retake), and removes nothing | settled by agent: Scope, In
- Q5 [fact] Which revision, size and licenses are pinned? | default: `Qwen/Qwen3-TTS-12Hz-1.7B-Base` at `fd4b2543…` (Apache-2.0, 4.54 GB); `qwen-tts` 0.1.1 (Apache-2.0) | settled by doc: ADR-0228 (Context, read from Hugging Face's and PyPI's APIs on 2026-12-15)
- Q6 [fact] Is there a `shuyi-audio` skill, or a voice skill from 2250? | default: neither; the section goes in `shuyi-dialogue`, where voiced lines are | settled by doc: `skills/` (no such skill), 2250's completion notes

## Scope

**In:**
- `shuyi voice make [--only <clip>]`: reads 2250's cast and 2251's
  plan, runs Qwen3-TTS as a separate process for each clip to make or
  make again, and writes the files the plan names, with a manifest of
  model revision, settings and a hash of the text, so a clip is made
  again only when its words, direction or voice change (2251's plan
  names all three). The game's tools give the cast and the plan's
  wanted clips through `GameTools::voices` (Q1); it also writes the
  game's voice manifest (Q3). `--only` makes one clip, or a line's
  clips, again and removes nothing (Q4).
- `shuyi voice setup`: installs the pinned model into a cache outside
  the project, only after the person (or an unattended agent's brief)
  says yes, naming the download and its size. `shuyi doctor` reports it.
- The MCP tool, marked as writing files inside the project only (3761).
- An ADR: voices come from an outside program, never linked; what is
  pinned; why output is the game's own.
- A skill section (shuyi-audio, or the voice skill 2250 wrote; neither
  exists, so `shuyi-dialogue`'s, Q6).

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

- [x] With a fake voice program, `shuyi voice make` writes exactly the clips the plan names, and a second run makes none.
- [x] Changing one line's words, or only its direction, makes only that clip again.
- [x] No engine crate or game depends on the model: `cargo tree` of the template shows nothing new.
- [x] The ADR names the license and the pinned revision.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Integration tests with a fake voice program; a manifest unit test.

## Completion notes

- `shuyi voice make [--only <clip>]`, the contract's `voice` (an
  operation and an MCP tool), in `crates/cli/src/contract/voice.rs`: the
  game's tools give `GameVoices` (the clips' folder, the manifest's name,
  the plan's wanted clips with their cast voices) through a new provided
  method, `GameTools::voices`, built with `GameVoices::from_plan` over
  the game's `Cast<VoiceSettings>` and 2251's plan. It runs the voice
  program once a clip (the request as JSON on its standard input, the
  clip written beside its file and then moved over it), keeps the record
  `made.ron` (`voice/made.rs`: per file, a hash of the words and
  direction, a hash of the voice's name, settings and sample bytes, the
  model's revision, the day), removes the clips it made that the plan no
  longer wants, and writes the game's voice manifest, which
  `voice::from_source` reads back (tested).
- `shuyi voice setup [--yes] [--cuda]` (`voice/qwen.rs`): says what it
  downloads, from where and how big, asks at a terminal or takes
  `--yes`, refuses without either; then a Python environment, `qwen-tts`
  0.1.1, the model `Qwen/Qwen3-TTS-12Hz-1.7B-Base` at
  `fd4b254389122332181a7c3db7f27e918eec64e3`, and the engine's driver
  `speak.py`, into `SHUYI_VOICE_HOME` or the system's cache folder.
  `voice make` runs only that revision, offline. `doctor` has an
  optional `voice-model` check.
- The MCP tool is marked destructive (`Access::loses`), not only
  writing: it replaces clips made again and removes the ones it made,
  which is how 3761 classes a tool that replaces files. Its only input,
  `only`, names a clip of the plan, never a path; the folder comes from
  the game's code.
- ADR-0228 records the outside program, the pin, the licenses read at
  the pinned revision (the model card, the package and its repository:
  Apache-2.0) and why the output is the game's own.
- Tests (`voice/tests.rs`, 16): a fake voice program, this test binary
  run again on `fake_voice_program`, makes exactly the five clips a
  two-scene script's plan names, and a second run makes none; a new
  direction, or new words for one variant, makes only that clip; new
  words as written give a new line id, so one new clip and the old one
  removed; a new sample makes its voice's clips again; a deleted file is
  made again; `--only` by file and by line id; a failed clip stops the
  run and keeps the clips before it; the record's hashes and its round
  trip (the manifest unit test); the arguments, the install's steps and
  the pinned check; doctor's line.

Deviations:

- The ticket's estimate was 1,100 lines; the PR is over 1,500 (below).
  Its split point, `voice setup`, was finished and tested before the
  count was read, and moving it (about 170 lines) would leave this PR
  over 1,500 still, so it lands here (work-ticket §3, *A split keeps
  finished work*).
- The skill section is in `shuyi-dialogue` (a bullet under *Keys and
  languages* and `references/voices.md`): neither `shuyi-audio` nor a
  voice skill of 2250's exists (Q6). A section of its own put the skill
  at 500 lines, and a game's copy without worked examples gains two, so
  CI's `templates (grid)` failed it at 502; 3995 makes `check-skills`
  count the game's copy.
- A new operation pushed the MCP tool list 2,227 bytes over its budget,
  which only goes down. The compacted output schemas now also leave out
  `format` below their top level (an annotation in JSON Schema 2020-12,
  which validates nothing; `minimum` and `type` stay), which made room:
  the list is 155,412 bytes with `voice`, and its budget went down from
  159,744 to 155,648.
- `contract::tests::each_answers_schema_names_its_own_op_and_no_other`
  matched another op's name anywhere as text, and `voice` is already an
  event's `kind` in `run`'s and the session's answers. It now reads the
  `const` of every `op` property at any depth, which is what it guarded
  (no other op's name as an `op` value), with a test of its own.

Coordinated: the sessions of 4007, 3502, 3799, 3974, 3364, 3975, 3993,
3949, 2184, 2525, 3942, 4002, 3980 and 3991 were told the files before
the first edit.
Coordinated: 4007 (#986 lands first; 4007 puts Op::Blender after Op::Voice, appends its own versions.json line, and makes its own room under the lowered tools/list budget)
Coordinated: 4002 (agreed #986 first; #987 landed first instead, so #986 merged it, kept both versions.json lines and added the combined fingerprint; the tool list stays under its budget with both)
Coordinated: 3975, 3980, 3974 (doctor.rs, lib.rs: separate hunks; the second to land keeps both, and the optional-check test lists gain `voice-model`)

Behaviour: shuyi-cli: `doctor` lists an optional `voice-model` check, which never fails it.
Behaviour: shuyi-cli: the MCP server's `tools/list` lists `voice`, and its tools' output schemas leave out `format` below their top level.
Behaviour: shuyi-cli: `GameTools` has a provided method `voices` (by default, not offered: `SH3001`).

No break: additive only (a provided method, a new op of a `#[non_exhaustive]` enum, new types).

Book: chapter 5's *Voices* says how `shuyi voice make` makes a game's clips, and chapter 10 lists the operation and its group.

`cargo tree`: no `Cargo.toml` or `Cargo.lock` changes, so no crate and no game gains a dependency; the model is reached only through a process.

Game: nothing to adopt; the game's tools leave `voices` at its default until it moves its own voice tool onto this (searched its checkout for `fn voices` and its `GameTools` impls: no clash).

Seen once, locally: `binary::a_running_server_moves_its_program_aside_so_a_build_can_write_a_fresh_one`
(`crates/cli/tests/it/binary.rs:816`, writing the twin) failed in one full
run of `shuyi-cli`'s tests and passed in four runs after; this change
doesn't touch the MCP server's program. No ticket: a first sighting
(`tools/flaky.ron`: a second one gets an entry and a ticket).

Follow-ups: 3995

Size: 1,877 counted lines, `voice setup`, the split point, was finished and tested before the count, and the PR stays over 1,500 without it.
