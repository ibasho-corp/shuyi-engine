---
id: "3869"
title: "A cast voice needs no recording: shuyi voice makes a speaker's sample from a written description"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3867"]
nick_input: none
completed:
touches: ["crates/cli/src/contract/voice.rs", "crates/cli/src/contract/voice/**", "crates/cli/src/contract/doctor.rs", "skills/shuyi-dialogue/references/voices.md", "docs/adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md"]
---

# 3869 — A cast voice from a written description

## Context

Found by the audit of 2026-12-22, by reading the code. `shuyi voice make`
(4006, done;
[ADR-0228](../../docs/adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md))
gives each speaker a voice copied from a recording: `VoiceSettings`
(`crates/cli/src/contract/voice.rs`) requires `sample`, a WAV or FLAC, and
`sample_text`, the words it says. The pinned model is Qwen3-TTS's *Base*
model, which only copies a voice. A sample that isn't there stops the run
with `SH3004`.

The skill (`skills/shuyi-dialogue/references/voices.md`) tells an agent to
write `sample: "voice/samples/narrator.wav"` and never says where that
file comes from. The engine ships none. So an agent asked to voice its
game reaches a step that only a person with a microphone, or with a
recording they may use, can finish. Nor does the skill say that copying a
real person's voice needs that person's permission.

The Qwen3-TTS family is said to have sibling models that make a voice
from a description in words. **Nothing in this repository confirms it**:
the audit's finding came from general knowledge. So the first step checks
it, and stops the ticket if it doesn't hold.

`D-2026-12-14.9` (`docs/decisions.md`) says a game's voices come from
Qwen3-TTS and that the engine pursues no image or music model. A sibling
voice model stays inside that.

## Nick input

None. Step 2 downloads a second model of several GB: ask the person at
the machine for the yes that `voice setup` needs. Without it, land step 1
as this ticket's PR and leave the rest in a new ticket.

## Scope

**In:**
- The skill says where a sample may come from: the developer's own voice,
  a recording whose license allows it, or a person who agreed to it; never
  a clip found somewhere. This stands whatever step 2 finds.
- `VoiceSettings` gains `describe: Option<String>`, an additive field
  (the type is `#[non_exhaustive]`). `sample` and `sample_text` stay
  required: they say where the made sample goes and what it says.
- `voice make`: when the file at `sample` is missing and `describe` is
  given, it makes the sample first, saying `sample_text` in the described
  voice. Every line is then copied from it, so a speaker keeps one voice.
- `made.ron` records each sample it made, by its path: a hash of
  `describe`, `sample_text` and `language`, the model and the day. A
  changed description makes the sample again, and its clips with it
  (their voice hash holds the sample's bytes). A sample with no record is
  a person's file and is never written over.
- `voice setup --design` installs the second model, after it names the
  size and asks. `doctor`'s `voice-model` line says whether it is there.
- ADR-0228 is amended: §2 (the second download), §3 (the second pin), §4
  (the field) and §5 (the record of samples).

**Out (do not do):**
- Built-in speakers of a model, or the `direction` of a line heard in the
  clip.
- Any hosted voice service, and any model that isn't Apache-2.0 or MIT.
- Shipping sample recordings with the engine.

**Estimated size:** about 750 lines (code 300, tests 280, docs 170).

## Implementation steps

1. The skill's text on samples and permission.
2. **Check, then decide.** Read the sibling model's card on Hugging Face:
   its name, license, files' size and revision, and whether `qwen-tts` at
   the pinned version runs it. Write them in the ADR as 4006 did. Then
   make three described voices by hand, and copy two lines from each with
   the Base model. **Stop here** if the license isn't permissive, if the
   package can't run it, or if the copied lines don't sound like one
   speaker to the person at the machine: land step 1, and record what was
   found in the ADR.
3. `qwen.rs`: the second model's constants, its folder, its size in
   `plan_text`, its steps behind `--design`, and how an install without it
   is told apart (its own revision file).
4. The driver: a request may ask for a voice from a description. The run
   loads the design model only if a sample must be made, and lets it go
   before it loads the Base model, so a graphics card needs room for one.
5. `make`: the samples first, then the clips. Without the design model
   installed, a missing described sample answers `SH1003` with the setup
   command.
6. The record, the tests, `docs/contract.md`, the skill's worked example
   (`describe` first), the book.

## Acceptance criteria

- [ ] The ADR names the model's repository, revision, size and license,
      each with where it was read, or says why the ticket stopped.
- [ ] With the fake program: a cast with `describe` and no sample makes
      one sample a voice, then its lines; a second run makes nothing.
- [ ] A changed description makes that voice's sample and clips again,
      and no other voice's.
- [ ] A sample file the record doesn't name is never written over, with a
      changed `describe` too.
- [ ] A cast with recordings and no `describe` behaves as before, and
      never needs the second model.
- [ ] Two languages that share a sample make it once.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the settings read with and without `describe`; `setup`'s plan and
  steps with `--design`; the record of a sample read back, and an old
  `made.ron` without one.
- Integration (`voice/tests.rs`): the runs above, with the fake program.
- By hand, with the real models: step 2.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
