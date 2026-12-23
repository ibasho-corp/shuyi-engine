---
id: "2504"
title: "Targets in the wizard: pick several export targets, check the picked modules' needs against them, and have the new game build every target's package on main"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2502", "3001", "3004", "3424"]
nick_input: none
completed:
---

# 2504 — Targets in the wizard

## Context

Nick, 2026-10-17 (`docs/decisions.md`): the wizard asks "what export
targets they want to support".
[ADR-0013](../../docs/adr/0013-starting-a-game-a-wizard-over-the-catalog-and-templates-made-of-parts.md)
§5 sets the rules:

- the picked targets fill the manifest's `targets` table (3001);
- the wizard runs the capabilities check (`capabilities_fit`, ADR-0012
  §1, the parked 3017) on the picked modules' `needs` against each
  picked target, and refuses a game that doesn't fit;
- the new game's CI checks and exports each picked target (3004);
- a target with its own duties brings a part (the Playdate's 1-bit
  patterns and controls check).

**From 3001 (done):** 2502 asks the targets question from the profiles
in `targets/`, each answer with its status, and refuses a planned one.
This ticket gives a planned profile its ticket, fills the manifest, and
adds the checks, the packages' workflow and the target parts.

ADR-0013 §5 doesn't say on which event the packages are built. The new
game's `ci.yml` runs on every pull request, and `release.yml` calls it as
its gates before its own export matrix. With the matrix in `ci.yml`, a
`desktop,web` game's pull request would run six jobs (the gates, the
plan, four exports) in place of one, and a tag would build each package
twice. The gates already run `cargo shuyi check --target all`.

Amended 2026-12-22 (audit): the packages are built on `main` in a
workflow of their own, not on every pull request.

**Either order with 3017** (parked): if 3017 is done, call its
`capabilities_fit` as below. If not, skip that check, add a `limits`
entry ("modules not checked against targets: 3017 isn't built"), and
3017 wires it in when it lands (its scope says so). Never add a second
per-module list of targets: `needs` is the one place a module says what
hardware it wants.

## Nick input

None.

## Scope

**From 2524 (done):** the eval's tasks (`evals/tasks/*.ron`) keep an
`unmeasured` entry, `("a Playdate build", ["2504"])`, because the grid
and blank templates list no `playdate` target. Once a new game can pick
`playdate`, give a task's reference the target, add `playdate` to the
task's `targets` if `cargo shuyi check --target playdate` passes on it,
and drop the entry.

**In:**
- **A planned target's ticket.** 2502's targets question shows a
  `planned` profile with its ticket and refuses it by flag (ADR-0013
  §6), but `Status::Planned` holds no ticket (3001). It gains the
  tickets that add the target, as `Planned(tickets: ["3014"])`: 3014
  for `switch`, 3015 for `android` and `ios`, and the `gba`, `nds` and
  `dsi` profiles' too if 3017 is done (if not, 3017 writes them, its
  clause says so). A bare `Planned` still reads, so a game's own
  profile keeps loading.
- **Either order with 3338:** if 3338 is done, `Status::Preview` gets
  the same `tickets` field as `Planned` (`Preview(tickets: ["3011"])`
  for `playdate`, `["3013"]` for `steam-deck`), and a bare `Preview`
  still reads; if not, nothing to do (3338 gives `Preview` the field
  when it adds the variant).
- **The check**, in the composer, if 3017 is done: for each picked
  target, `capabilities_fit(profile, needs)` over the picked modules'
  `needs` (and the template parts' stage needs, if a part declares any).
  Any problem is `ComposeError::DoesNotFit { target, problems }`, which
  prints 3017's own error text. It runs before anything is written.
  `left_out` entries are printed as warnings.
- **The manifest:** for each picked target, a `targets` entry `(frame:
  (w, h), scale: integer | fit, text_px)`. **From 3001 (done):** a
  profile has no default frame or scale (`display.sizes` is empty for
  `desktop` and `web`), so the entry takes the template's frame and
  font cell, as the templates' `desktop` and `web` entries do (384 ×
  384, `integer`, 16). That frame is taller than the Playdate's 240 px,
  so `target-playdate` brings its own entry (below).
- **The new game's packages:** a small workflow of its own in the base
  part, `.github/workflows/packages.yml`. `ci.yml` gets no export job.
  - It runs on a push to `main` that changes more than Markdown, with a
    `concurrency` group that cancels an older run on the branch. A
    commented `pull_request:` line lets a developer turn it on for pull
    requests.
  - Its matrix comes from `cargo shuyi export --plan --json`, as
    `release.yml`'s `plan` job makes it (3050, done: the `build` entries
    through `jq`), and each entry calls the base's `export.yml` (inputs
    `target`, `host`, `container`; ADR-0114). So the game's targets are
    named once, in `shuyi.ron`, and the plan gives each exporter's runner
    and container.
  - An entry the plan marks `check-only` (the Playdate, whose SDK CI
    can't have) builds nothing: the gates' `check --target all` checks
    it. A game with no package CI builds skips the exports and passes.
  - It has no `workflow_dispatch`: `release.yml`'s is a dry run that
    builds every package and releases nothing, on any branch. That is how
    a developer finds a break that shows only on Windows or macOS before
    the merge; the workflow's comment and an amendment to ADR-0013 §5 say
    so.
- **Either order with 3071:** if 3071 is done, the plan lists
  `linux-arm64` and `packages.yml` builds it like the rest; if not,
  nothing to do (the plan gains it when 3071 lands).
- **Target parts** in the built-in template:
  - **From 3002 and 3038 (done):** the templates' tools offer their
    controls (`GameTools::controls`), and their keymaps have an empty
    `targets: {}`. `playdate` and `steam-deck` have no keyboard, so
    `check --target` fails a game that lists one without a table of
    buttons for it, and so does the template's
    `every_screen_declares_its_actions_and_they_fit_every_target`
    test. Each part below adds its target's table to the keymap's
    `targets`: `"playdate"` on the d-pad, A (`East`) and B (`West`),
    and `"steam-deck"` on the pad, with every screen's actions on it;
  - `target-playdate`, when `playdate` is picked: its `shuyi.ron`
    entry, with a frame that fits 400 × 240 (or `scale: fit` and a
    `text_px` that passes), its keymap table, and a pattern map with
    the template's roles, `files/palette@onebit.ron`. **From 3006
    (done):** `check --target` checks the map only through
    `GameTools::one_bit`, which neither template's tools offer yet
    (grid's `Tools`, `BasicTools`), so the check only says the one-bit
    patterns aren't checked. The part's tools offer the map, and
    `frame_one_bit` for `frame-png --target playdate`, as
    `examples/hello-grid/src/tools.rs` does (`BasicTools` could offer
    the map when the game's files hold one);
  - `target-steam-deck`, when `steam-deck` is picked: its keymap table.
    **Either order with 3012:** if 3012 is done, the plan lists its
    exporter and `packages.yml` builds it with nothing added; if not,
    nothing to do (the plan gains it when 3012 lands).
- **The JSON** of `--questions` (3424) gives each module's `needs` and
  each target's capabilities, if 3017 is done, so an agent can explain a
  refusal before it happens. If not, 3017 adds them (its clause says
  so).

**Out (do not do):**
- new exporters or backends (3004, 3010, 3012);
- choosing frame sizes for the developer beyond the template's frame
  and the Playdate part's entry;
- parked targets (3014–3016, 3021, 3024) beyond showing them as planned;
- the capabilities types and the check themselves (3017).

## Implementation steps

1. Give a planned profile its tickets (`Status::Planned`).
2. Add the check to the composer, before writing, or the `limits` entry
   if 3017 isn't done.
3. Write the manifest entries, and `packages.yml` in the base part (the
   calls to 3050's `export.yml`, from its plan), with the ADR-0013
   amendment.
4. Write the Playdate part (its `shuyi.ron` entry, keymap table and
   pattern map, and tools that offer the map) and the Steam Deck part
   (its keymap table).

## Acceptance criteria

- [ ] `shuyi new demo --no-input --targets desktop,web,playdate` makes a
      game whose manifest lists three targets. Its gates check each of
      them, and its `export --plan` has a `build` entry for `windows`,
      `linux` (in the sniper container), `macos` and `web`, and a
      check-only one for the Playdate.
- [ ] `packages.yml` takes its matrix from that plan and runs on a push
      to `main`; `ci.yml` has no export job, so a tag builds each package
      once (a test over the new game's workflows' text).
- [ ] If 3017 is done: a fixture module with `needs.three_d =
      "software"` picked with `--targets playdate,web` passes, and with
      a fixture profile of `three_d: none` fails before writing, with
      3017's error text. If 3017 isn't done: the `limits` entry is
      there.
- [ ] A planned target by flag (`--targets switch`) fails with its
      status and ticket 3014.
- [ ] The new game made with `desktop,web` passes `shuyi check --target
      all` in CI.
- [ ] The game made with `--targets desktop,web,playdate,steam-deck`
      passes `shuyi check --target all`, with no controls problem and
      no limit saying the controls or the one-bit patterns aren't
      checked.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the needs × target check (or its `limits` entry); manifest
  entries from the template and the target parts; a planned profile's
  tickets, and a bare `Planned` still read.
- Integration: the three-target game above; the refusal; the CI job
  builds the `desktop,web` game and runs its checks.

## Completion notes
