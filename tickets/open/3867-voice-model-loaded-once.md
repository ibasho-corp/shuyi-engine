---
id: "3867"
title: "shuyi voice make loads the speech model once a run, not once a clip"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3866"]
nick_input: none
completed:
touches: ["crates/cli/src/contract/voice.rs", "crates/cli/src/contract/voice/qwen.rs", "crates/cli/src/contract/voice/speak.py", "crates/cli/src/contract/voice/tests.rs", "docs/adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md"]
---

# 3867 — voice make loads the speech model once a run

## Context

Found by the audit of 2026-12-22, by reading the code. `make`
(`crates/cli/src/contract/voice.rs`) calls `speak` for each clip, and
`speak` starts the voice program anew. `voice/speak.py` imports PyTorch,
runs `Qwen3TTSModel.from_pretrained` on a 4,544,229,700-byte model
(`qwen::MODEL_BYTES`), says one line and exits. A script of 200 lines
loads the model 200 times.

[ADR-0228](../../docs/adr/0228-voices-come-from-qwen3-tts-run-as-an-outside-program.md)
chose this knowingly: "One process a clip loads the model each time … a
batch mode is a later choice if the time matters". It set the long
process aside because it is "a protocol of its own and a crash that loses
the run". With 3866 a stopped run loses at most the clip in hand, so the
second reason is gone. The first is a cost to weigh against a measured
gain.

**Nobody has measured the load.** An estimate for a CUDA card: 15 s to
import and load, 4 s to say a line. 200 clips then take 200 × (15 + 4) s =
63 min today, and 15 + 200 × 4 s = 14 min with one load, about 4.7 times
faster. On a processor the ADR says a clip takes minutes, so the gain
there is small. Step 1 measures it.

## Nick input

None. Step 1 needs Qwen3-TTS installed. `voice setup` downloads about
7 GB and needs a person's yes: ask the person at the machine for it if
`shuyi doctor`'s `voice-model` line says it isn't there. Without that
yes, stop at step 1 and leave the ticket open with a `## Progress` line.

## Scope

**In:**
- One process a run. It reads one JSON request a line until its input
  closes, and answers one line a clip: the clip was written, or why not.
  It starts at the first clip to make, so a run with nothing to make
  loads nothing.
- A failed clip still stops the run with the program's error, as today.
  The clips before it are kept (3866).
- The driver a `shuyi` runs is its own. `installed_in` (`qwen.rs`) checks
  only the model's revision, and `speak.py` is written only by `voice
  setup`, so a machine set up before this ticket would keep the old
  driver. That driver reads its input to the end, so a runner that waits
  for an answer first would wait for ever. Pass the embedded text to
  Python (`python -c <text> --model <folder>`, as `qwen::steps` already
  does for the download) instead of a file in `SHUYI_VOICE_HOME`, which
  two engine versions on one machine share.
- ADR-0228 is amended: §1 (the protocol), §2 (no `speak.py` in the
  folder), the consequence and the alternative it set aside, with the
  numbers of step 1.

**Out (do not do):**
- Several clips in one model call, or several processes at once.
- A time limit on a clip.
- Any change to what makes a clip stale (`why`, `Record::of`).
- Another model (3869).

`VoiceProgram` and `make` are public, and `VoiceProgram`'s doc states the
protocol (one request, exit 0). No signature changes, so the notes need a
`Behaviour:` line for a caller with a program of its own. The worker
searches the game for `VoiceProgram` first and says what it found.

**Estimated size:** about 450 lines (code 180, tests 180, docs 90).

## Implementation steps

1. **Measure, then decide.** On a machine with a CUDA card and the model
   installed, time in `speak.py`: the imports, `from_pretrained`, and
   `generate_voice_clone` for ten lines of ordinary length. Write the
   three numbers into the ADR. **Stop here if the imports and the load are
   under a third of one clip's whole time:** close the ticket with the
   numbers and the reason in ADR-0228, and no other change.
2. `speak.py`: load once, then loop. Read `sys.stdin.buffer` and decode it
   as UTF-8: the request holds raw UTF-8, nothing sets `PYTHONUTF8`, and
   on Windows text input may use another code page (read from the code,
   not run). Keep a copy of standard output for the answers and point
   both `sys.stdout` and file descriptor 1 at standard error, so a
   library's print can't corrupt an answer. Catch an exception per
   request and answer it.
3. Start each answer line with a mark, as the MCP host does with `REPLY`
   (`crates/cli/src/mcp/host.rs`), and skip lines without it. The tests'
   fake program is the test binary run with `--nocapture`, and its test
   runner prints lines of its own.
4. `voice.rs`: replace `speak` with a `Speaker` that holds the child, its
   input and a reader. A thread drains standard error and keeps its tail,
   so a full pipe can't block the program. When the program ends before
   it answers, wait for it and report the exit code and the tail, as
   today.
5. End the run by closing the input and waiting for the program. Dropping
   the `Speaker` on an error does the same, then kills it.
6. Check whether `qwen-tts` 0.1.1 can build a voice's clone prompt once
   and reuse it. If it can, keep one per sample; if not, say so in the
   notes.
7. `voice setup` stops writing `speak.py`; the tests that read that file
   change with it. Then the ADR and `docs/contract.md`'s `voice` section.

## Acceptance criteria

- [ ] ADR-0228 holds the measured import, load and per-line times, the
      machine they were taken on, and the time of ten clips before and
      after. The target: ten clips in one load plus ten times the
      per-line time, within 20%.
- [ ] Five clips to make start the fake program once; a second run with
      nothing to make starts it no time. The existing tests of what is
      made, kept and refused pass, with only their count of starts
      changed.
- [ ] A clip whose request fails answers the program's own error, and the
      clips before it are recorded.
- [ ] A program that dies while it makes a clip gives an error with its
      exit code and the last lines it wrote to standard error, and never
      hangs.
- [ ] A `SHUYI_VOICE_HOME` that holds an old `speak.py` is used with the
      new driver.
- [ ] Words outside ASCII reach the program unchanged (a request with
      `Ł` and `の`).
- [ ] The check that keeps the gain: the test that counts one start for
      five clips.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`voice/tests.rs`): the fake program loops over its input,
  logs its starts apart from its clips, prints a line without the mark
  before an answer, and can fail, stay silent or exit in the middle of a
  request.
- By hand, with the real model: ten clips, noted in the ADR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
