---
id: "3994"
title: "capture.py records the in-house backend alone, with no old probe or page"
type: infra
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3942"]
nick_input: none
completed:
---

# 3994 — capture.py records the in-house backend alone

## Context

Ticket 3942 gave the in-house sound backend limits of its own (`budget.ron`'s
`own`, read from its own `perf.jsonl`, its CPU a ratio to a reference
workload run in the same job), and made the gate judge an in-house row with
no `old_new` row: no `old-new` cells, and the decoders' and mixer's shares
read from the in-house row's own folder (`speed_cells` in
`crates/xtask/src/sound_parity.rs`). 3942's step 5 was the recording side,
and was split off here at its `**Split:**` point (900 lines).

Today `tools/sound-parity/capture.py` can't record the in-house backend
without quad-snd: `native`, `windows` and `macos` need `--probe` (the old
probe), `write_backends` writes `decoders.jsonl` and `mixer.jsonl` only from
the old player, and always runs `write_old_new` for the new one; `browser`
always opens the old page and opens the new one beside it
(`new.open(old)`). Ticket 3079 removes quad-snd and deletes the old side of
`capture.py`, which needs a script that already works without it.
[ADR-0067](../../docs/adr/0067-sound-parity-is-judged-from-a-real-sink-against-expected-signals.md)
and its extension by 3942 say what the gate judges.

## Nick input

None.

## Scope

**In:**

- `native`, `windows` and `macos`: `--probe` becomes optional when
  `--new-probe` is given (one of them is required). With no old probe,
  `write_backends` records the in-house backend as now (its runs, its
  `perf.jsonl` with the reference side), writes `decoders.jsonl` and
  `mixer.jsonl` from the in-house player into its own folder, and writes no
  `old-new.jsonl`.
- `browser`: `--page` becomes optional when `--new-page` is given. With no
  old page, the new page's `Browser` opens a browser of its own (`open()`
  with no `beside`), and its row writes `decoders.jsonl` and `mixer.jsonl`
  from it, with no `write_old_new`.
- The docstring at the top of `capture.py` and `tools/sound-parity/README.md`
  say how to record the in-house backend alone.

**Out (do not do):**

- Changing CI's workflow (`sound-parity.yml`): it keeps passing both probes
  and both pages until 3079 removes quad-snd.
- Removing anything of quad-snd, the old probe or `old_new`: 3079 does.
- Any change to the gate (`crates/xtask`): 3942 made it judge an in-house
  row alone.

**Estimated size:** about 300 lines (code 100, tests 160, docs 40).

## Implementation steps

1. In `capture.py`'s `main`, refuse a `native`, `windows` or `macos` run
   with neither `--probe` nor `--new-probe`, and a `browser` run with
   neither `--page` nor `--new-page`.
2. `native`, `windows`, `macos`: build `old` only when `args.probe` is
   given. `write_backends` takes `old: Native | Metered | None`: for the
   new player it calls `write_decoders` and `write_mixer` when `old` is
   `None`, and `write_old_new` only when it isn't.
3. `browser`: stage and open the old page only with `--page`; open the new
   page's browser on its own without one, and write its decoders and mixer
   then, in place of `write_old_new`. Close each browser it opened.
4. The docstring's usage lines and the README's *A new backend* section.

## Acceptance criteria

- [ ] `capture_test.py`: a native run with `--new-probe` alone writes
      `perf.jsonl`, `decoders.jsonl` and `mixer.jsonl` into
      `linux-in-house/` and no `old-new.jsonl` (the steps of
      `write_backends` mocked, as its `Backends` tests do).
- [ ] `capture_test.py`: a browser run with the in-house page alone does the
      same into `browser-in-house/`, its browser opened on its own.
- [ ] A run with neither probe (or neither page) is refused with a message.
- [ ] CI's sound jobs record what they recorded before (both probes), and
      every cell passed before still passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `python tools/sound-parity/capture_test.py` pass locally.

## Tests required

- Python (`tools/sound-parity/capture_test.py`): the in-house probe alone,
  the in-house page alone, and the refusal of neither.

## Completion notes
