# ADR-0228: Voices come from Qwen3-TTS, run as an outside program on the developer's machine, pinned, and what it makes is the game's own

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 4006 (this); 2250 (the cast), 2251 (the plan);
  2922 (parked: generative art and sound); 4007 (Blender, the other
  outside program)
- **Extends:** ADR-0005 (the contract gains `voice`, an operation and an
  MCP tool)
- **Governs:** `crates/cli/src/contract/voice.rs`,
  `crates/cli/src/contract/voice/`

## Context

Nick decided on 2026-12-14 that Qwen3-TTS is good enough for a game's
voices (he uses it for Visions of Shuyi) and that the engine pursues no
generative image or music model (`D-2026-12-14.9`). The engine already
says which voice says each speaker's lines (2250's `Cast<S>`, generic
over the voice tool's settings) and which clips a language needs (2251's
`voice::plan`). Nothing turned those into sound files: each game wrote
its own tool, as Visions of Shuyi did (its ADR-0107).

Qwen3-TTS is a Python package, `qwen-tts`, over PyTorch, with model
weights on Hugging Face. Checked on 2026-12-15:

- the model, `Qwen/Qwen3-TTS-12Hz-1.7B-Base`, at revision
  `fd4b254389122332181a7c3db7f27e918eec64e3` (its last commit, of
  2026-01-23): the model card says `license: apache-2.0`, and the files
  come to 4,544,229,700 bytes;
- the package, `qwen-tts` 0.1.1 on PyPI: `Apache-2.0`; its repository,
  `github.com/QwenLM/Qwen3-TTS`: Apache License 2.0;
- what the package pulls in (PyTorch, torchaudio, transformers,
  accelerate, librosa, soundfile, sox, onnxruntime, einops, gradio): BSD,
  MIT, ISC and Apache-2.0 licenses.

## Decision

1. **An outside program, never linked.** `shuyi voice make` (the
   contract's `voice`, an operation and an MCP tool) runs the voice
   program as a separate process, once a clip, with the clip's request
   as JSON on its standard input (`text`, `direction`, `language`,
   `sample`, `sample_text`, `out`); the program writes the clip to `out`
   and exits 0. No engine crate and no game depends on the model, Python
   or PyTorch: the runner is in `shuyi-cli`, a developer's tool, and
   speaks to the program only through a process.
2. **Installed on request, outside the project.** `shuyi voice setup`
   says what it downloads, from where and how big, and installs only
   after the person says yes (or `--yes`, which an unattended agent
   passes only when its brief says so): a Python environment with the
   package, the model at the pinned revision, and the engine's small
   driver, `speak.py`, into `SHUYI_VOICE_HOME`, else
   `shuyi/voice/qwen3-tts` in the system's cache folder. The MCP server
   never installs it. `shuyi doctor` reports it as an optional check,
   `voice-model`.
3. **Pinned.** The model's revision and the package's version are
   constants of `contract::voice::qwen`. `voice make` runs only the
   pinned revision, offline (`HF_HUB_OFFLINE=1`). Moving the pin amends
   this ADR: the licenses are read again at the new revision.
4. **The game says what to make.** A game's tools give, through
   `GameTools::voices`, the clips' folder, the manifest's name and the
   clips its plan wants with their cast voices
   (`GameVoices::from_plan`, over the game's `Cast<VoiceSettings>` and
   `voice::plan`): the game knows its variants, its tokens and its
   speakers; the engine knows how to run the program. `VoiceSettings` is
   the cast's settings type for this tool: a sample to copy, the words
   it says, and a language.
5. **A record of what made each clip.** Beside the clips, `made.ron`
   records for each file the model's revision, a hash of its words and
   direction, a hash of its voice (the name, the settings and the
   sample's bytes) and the day. A clip is made again only when one of
   them changed, or its file is gone; a clip the plan no longer wants,
   which the record shows this tool made, is removed. `--only` makes one
   clip (or a line's clips) again and removes nothing. Then it writes the
   game's voice manifest, which `voice::from_source` reads, from the
   record: `made_by: Generated(tool: "Qwen3-TTS", model: <repo>@<revision>,
   date: ...)`.
6. **The output is the game's own.** The clips are sound files the game
   ships like any other; the weights' license (Apache-2.0) puts no terms
   on what the model generates. The engine's driver, `speak.py`, is the
   engine's own code (MIT OR Apache-2.0), calling an Apache-2.0
   package, so shipping it with `shuyi-cli` raises no license question,
   unlike a `bpy` script (4007).

## Consequences

- A game gets voices with two commands and one method of its tools,
  where Visions of Shuyi wrote about 1,000 lines.
- The download is large (the model 4.5 GB, PyTorch 2 to 4 GB), and a
  clip takes seconds on a CUDA card, minutes on a processor: `--cuda`
  installs PyTorch's CUDA 12.8 build.
- One process a clip loads the model each time. It keeps the protocol
  plain and a failed clip from taking the run's other clips with it; a
  batch mode is a later choice if the time matters.
- The base model takes no direction in words: the direction still makes
  a clip again when it changes, and reaches a program that can use it.
- A game whose voices are recorded by people, or made by another tool,
  doesn't use `voice make`; the cast and the plan stay generic.

## Alternatives considered

- **Linking a speech model into the engine** (ONNX through a Rust
  runtime): a dependency of the engine and a model to ship, against
  rule 7's spirit and `D-2026-12-14.9`'s "outside the engine".
- **A hosted voice service:** out of the ticket's scope, costs money and
  can close (Visions of Shuyi's ADR-0107 found three closing).
- **Running the model in one long process for all clips:** faster, but
  a protocol of its own and a crash that loses the run; one process a
  clip first.
- **No record, comparing against the voice manifest alone:** the
  manifest holds the words, the direction and the voice's name, but not
  the settings, the sample or the model's revision, so a new sample
  would never make its clips again.
