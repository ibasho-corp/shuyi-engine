---
id: "3374"
title: "The headphone-unplug cell is shown red on the output from before 3365's fix, and a real-device sound check runs before each game pin bump"
type: bug
milestone: "Engine: in-house platform"
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3374 — The headphone-unplug cell is shown red on the output from before 3365's fix, and a real-device sound check runs before each game pin bump

## Context

Found by the retro of PRs #838–#941 (2026-12-14). No friction review: a
guard nobody saw fail.

**The job:** a sound bug that only a real device shows is caught before
the game takes the engine, not by the owner listening after.

The game plays on the in-house sound: its `Cargo.toml` (lines 39–40)
turns `in-house-sound` on, since game#1241 (game PR #1016, 2026-12-13),
at engine pin `670e4f93`. So this ticket changes what the game gets
(tier 0).

**This came back: a CI cell that stands for a real device event was
green while the real event failed, twice in a row.**

- **3031 / 3087** (#838): CI's `device-loss` cell takes the one virtual
  endpoint away and gives it back, and was green (heard again 15 to 31
  ms after, `tickets/done/3087-…md`, Context). Nick unplugged real
  headphones with speakers beside them, and the music went silent.
- **3365** (#848) fixed it (`crates/sound-out/src/system.rs` and
  `system/rules.rs`: a stream CPAL's default device refuses with
  `RPC_E_CHANGED_MODE` opens on the endpoint itself) and added the
  `device-move` cell as its CI guard: CI installs a second Scream
  endpoint and moves the default between the two with
  `IPolicyConfig::SetDefaultEndpoint` while music streams
  (`.github/workflows/sound-parity.yml`, the step *Move the default
  endpoint while music streams*; `tools/sound-parity/capture.py`,
  `move_and_listen` and `--move-device`; `tools/sound-parity/wasapi.py`). A move of the default is not a device arriving or leaving,
  and the real failure came from a device leaving and arriving.
  3365's notes (lines 211–214) say the `device-move` cell fails on
  `0839c3e5`, but no run shows it: #848's body names no such run, and
  `0839c3e5` has neither the cell nor `--move-device`, so it can't have
  run there. `budget.ron` still says, above `device_move_ms`, "No run has
  measured the move yet".

The fix holds on Nick's machine (his sign-off on #848). What doesn't
hold is the guard: nothing shows that the cell would go red if the bug
came back.

**Every sound gate runs on a virtual device.** Linux records a
PulseAudio null sink, Windows a Scream endpoint through WASAPI loopback,
macOS Shuyi Loopback (`tools/sound-parity/README.md`). The real-device
bugs of this backend were each found by hand on Nick's Windows machine
(Realtek over S/PDIF), with `crates/app/examples/sound_probe.rs`:
3365 (unplugged headphones), 3369 (the first sound about 1.6 s late
after a quiet minute) and 3370 (the game's thread held 1.6 to 3.3 s
while the device woke). No step runs that check before the game moves
its pin, and the game took the in-house sound at a pin without
3369–3372's fixes (the retro, §2.1).

Amended 2026-12-22 (audit): the steps name `capture.py`'s `--probe`, and the
give-up chain's step is gone with the chain (3079, done).

## Nick input

None.

## Scope

**In:**

- **Each cell that stands for a device event is shown red.** `budget.ron`
  gains, beside each such limit (`device_loss_ms`, `device_move_ms`, and
  any cell step 3 adds), a `shown_red` entry: the branch's commit, the
  CI run id and the fix it undid. `cargo xtask sound-parity gate` (its
  budget's reading in `crates/xtask/src/sound_parity.rs`) fails a
  device cell with none. This is the class's guard: a cell for a device
  event that no run has shown failing on the bug can't be added.
  Its shape: a section `shown_red` keyed by the limit's name
  (`"device_move_ms"`, …), each `(commit: "<hex>", run: Some(<id>),
  undid: "<the fix>", red: true)`; a cell that stayed green has
  `red: false` and `held_by: "<the check that holds it>"`. The device
  cells are the budget's `device_*_ms` sections, so a new one needs its
  entry.
- **The red runs.** A scratch branch from `main` per cell, with the fix
  it guards undone, run once through `calibrate.yml`
  (`gh workflow run calibrate.yml --ref <branch> -f job=sound-parity -f count=1`):
  - `device-move`: #848's change to `crates/sound-out/src` reverted
    (`git show 5630e5b00 -- crates/sound-out/src`, applied in reverse,
    with only what `main` needs to build resolved by hand);
  - `device-loss`: the output's rebuild of a lost stream turned off in
    `crates/sound-out/src/system.rs`: its error callback no longer sets
    `lost` (`lost.store(true, …)`), so a stream whose
    device went is never built again.
  The probe, the capture and the workflow stay `main`'s, so the cell is
  the one CI runs.
- **If a cell stays green on its revert, it doesn't guard its bug.**
  Then step 3 adds a `device-unplug` cell that makes a device leave and
  arrive as a jack does: with two Scream endpoints and the second the
  default, the second is disabled while music streams (`Disable-PnpDevice`,
  as `device-loss` does: the default goes to the first, the other one
  staying), then enabled and made the default again. The cell holds the
  music heard within `device_move_ms` of each change and still sounding
  at the end, and is shown red on the same revert. If that is green on
  the revert too, Scream can't make the refusal happen: the README says
  so, `device-move`'s comment in `budget.ron` says it holds a move only,
  its `shown_red` names the run that stayed green (`red: false`,
  `held_by: "device-check --unplug"`), and the real-device check
  (below) holds the unplug instead with its `--unplug` step, made part
  of each run.
- **`device_move_ms`'s comment** names the times its CI runs measured
  (the comment says none has).
- **A real-device check**, a command a person runs on a machine with a
  real sound output:
  - `tools/sound-parity/capture.py device-check --probe <bin> --dir <d>`
    (a new mode, Windows): waits 65 s with nothing played by it (3369's and 3370's
    "quiet minute"), then runs a new `device_check` scenario in
    `tools/sound-parity/scenarios.ron` on the in-house probe while the
    default endpoint is recorded through `wasapi.py`'s `Loopback`
    (`capture.py`'s `LoopbackRecorder`), without the silent stream the
    `windows` mode opens to keep the endpoint awake (`wasapi.Endpoint()`,
    `keeper` in `capture.py`'s `windows`): it would wake the device (3369's notes).
    The scenario, in the steps `scenarios.ron` already has: `Load` of
    `music_a` and `music_b` in its setup (as `crossfade`), a looped
    effect `Start(1, "loop", 1.0)` and `Stop(1)` 50 ms later, then
    `Music` alternating `music_a` and `music_b` eight times 200 ms apart
    (seven changes), a `Tick` each 100 ms to 8 s. It writes `device-check.jsonl`
    with the probe's `firsts`, `output`, `state` and `step` lines and the
    recording's onsets. It refuses a virtual output, naming it: the
    default endpoint's friendly name holding `Scream`, `Shuyi Loopback`
    or `null` (any case).
  - `--unplug` adds `unplug_music`'s steps (in `scenarios.ron` already)
    with prompts ("Unplug the headphones now", "Plug them back now"):
    the person unplugs and plugs back while it plays.
  - The `known: "3373"` mark (below) is an optional `known` field on a
    check of `device_check`: its failure is printed as known, with the
    ticket, and doesn't change the exit code.
  - `cargo xtask sound-parity device-check --dir <d>` judges it against
    a new `device_check` section of `budget.ron`: the game's thread held
    no more than a frame (`rate_hold_ms` plus `open_hold_ms` at most 17,
    3370's criterion); the first sound from the open within a limit set
    a quarter past 3369's cold median after its fix (1,621 ms, so 2,030
    ms); the music's clock not ahead of what was heard, 3369's *Clock
    ahead of heard* (the most a `step` line's `secs`, `music_playing`'s,
    exceeds the time since its own track was first heard: the first
    onset in the recording at or after that track's `Music` step, not
    the recording's first, which is the loop's; `secs` restarts with
    each track, `player.rs` 784–806), within a limit
    set a quarter past the worst 3369 measured after its fix (11 ms, so
    14 ms). That one catches 3369's bug, whose clock ran 701 to 780 ms
    ahead cold (`tickets/done/3369-first-sound-late-after-a-quiet-spell.md`,
    the table), where the first sound alone (1,681 ms before the fix)
    passes its limit. The stopped loop not heard after the first callback; the last
    track heard and the six before it not; `kept_most` reported. It
    prints one line to paste in a PR, with the machine's device name,
    and exits 1 on a failure.
  - `tools/sound-parity/README.md` gets a section, *A real device*: when
    to run it (before a game's pin passes any engine PR that touches
    `crates/sound`, `crates/sound-out` or `crates/app/src/audio`), the
    commands (a PowerShell block too), and what each check stands for.

**Either order with 3373:** if 3373 is done, the track changes are
judged like the other checks; if not, `budget.ron` marks that check
`known: "3373"`, a failure of it is printed and doesn't fail the
command, and 3373 removes the mark.

**Out (do not do):**

- The game's step that runs the check when its pin moves: a game ticket
  (the game's `engine-pin` skill), filed with this one.
- Changing when the sound jobs run (3908), or where Linux records (4261).
- The in-house backend's own limits, and the reference workload: 3942.
- macOS and Linux real devices: the check refuses to run there with a
  line saying so, until a ticket measures them.
- Fixing a bug the check finds: a ticket of its own.

**Estimated size:** about 1,100 lines (code 450, tests 350, docs 150,
data 150).

**Split:** past 1,000 lines, split off the real-device check (steps 5–7)
into a new ticket.

## Implementation steps

1. **The red runs** (Scope): a branch per cell, the revert, one
   `calibrate.yml` run each. Fetch each run's artifacts by artifact id
   (`gh api`), not `gh run download`, which can return an earlier
   attempt's. Read the cell's verdict from the matrix.
2. **`shown_red`** in `budget.ron` and the gate's reading of it
   (`Budget` in `crates/xtask/src/sound_parity.rs`), with a test that a
   device cell without one fails, and the version raised.
3. **If needed, `device-unplug`** (Scope): `capture.py`'s
   `--unplug-device` beside `--move-device`, its cell, its limit, its red
   run, and its step in `sound-parity.yml` after the move.
4. `device_move_ms`'s comment, from this branch's CI runs.
5. **The scenario** `device_check` in `scenarios.ron` (`backends:
   Some([])`, as `device_move`).
6. **`capture.py device-check`** and its `--unplug` (Scope), with tests
   in `capture_test.py`: a virtual device refused, the jsonl written
   from canned probe lines.
7. **`cargo xtask sound-parity device-check`**, its budget section and
   its tests in `crates/xtask/src/sound_parity/tests.rs`: each check
   passed and failed from a canned `device-check.jsonl`, the `known`
   mark, and the printed line.
8. **Run it** on a Windows machine with a real output and put its line
   in the completion notes. A session on the owner's Windows machine
   (Realtek over S/PDIF, where 3369 and 3370 measured) runs it itself:
   it needs no one at the machine, only a quiet minute; `--unplug` needs
   a person and is not part of this run unless step 3 made it the
   unplug's only check. A session with no real output (a cloud
   container) works this ticket on that machine instead.
9. The README's section, then every `xtask` test.

## Acceptance criteria

- [ ] `budget.ron` names, for `device-move` and `device-loss`, a CI run
  on a branch with their fix undone and what the cell said there.
- [ ] Each device cell is either red on that run, or the README and
  `budget.ron` say what it doesn't hold and which check holds it instead.
- [ ] The gate fails a device cell with no `shown_red`, by test.
- [ ] `device_move_ms`'s comment names measured times.
- [ ] `cargo xtask sound-parity device-check` passes and fails each check
  from canned recordings, by test (the clock check failing on a clock
  701 ms ahead, as 3369's before its fix), and refuses a virtual device.
- [ ] The check was run on a real Windows output after a quiet minute,
  and its line is in the completion notes.
- [ ] The README says when to run it and how, with a PowerShell block.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/sound_parity/tests.rs`): `shown_red` required;
  each `device_check` check passed and failed; the `known` mark.
- Python (`capture_test.py`): a virtual device refused; the jsonl from
  canned probe lines.
- Integration: the red runs and one CI run of this branch, named in the
  completion notes; one run of the check on a real device.

## Completion notes

*(Filled in by the session that completes the ticket. A `Guard:` line
names `shown_red`'s check.)*
