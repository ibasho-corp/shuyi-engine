---
id: "3359"
title: "macOS builds for Apple silicon alone: no Intel slice in a package, a release or CI, and the floor written down"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3359 — macOS builds for Apple silicon alone

## Context

Nick's [decision of 2026-11-29](../../docs/decisions.md#2026-11-29-macs-from-the-m1-on-no-older-macs):
Shuyi supports Macs with Apple silicon, the M1 and later, and no Intel Macs. macOS
14.2 may be the floor, since every M1 runs it, so the import of
`AudioHardwareDestroyProcessTap` that CPAL 0.18.2 makes
([ADR-0142](../../docs/adr/0142-in-house-sound-on-linux-and-macos-quad-snds-alsa-bindings-are-alsa-syss.md))
needs no workaround. The ticket that would have made one is dropped.

What we build still has an Intel half, from 3004 and 3032:

- `shuyi export macos` builds `aarch64-apple-darwin` and `x86_64-apple-darwin` and
  joins them with `lipo` (`crates/cli/src/export/desktop.rs`, its `triples`); the
  export workflows add both targets (`.github/workflows/export.yml` and the
  template's `templates/shuyi-default/base/.github/workflows/export.yml`).
- `sound-macos` in `.github/workflows/sound-parity.yml` runs on `macos-15` and
  `macos-15-intel` and builds the probe for both architectures, joined.
- A release builds `shuyi` for `x86_64-apple-darwin` too (`.github/workflows/binaries.yml`,
  `docs/releasing.md`), and the install scripts may pick it.
- The docs say "Apple silicon and Intel Macs": `docs/targets/desktop.md`, the book's
  `site/content/learn/book/targets-and-export.md`, the skill pack's
  `skills/shuyi-ship/SKILL.md`. `docs/targets/desktop.md` names no macOS floor.
- ADR-0142 and `tools/sound-parity/mac-floor.sh`'s message still send a reader to the
  dropped ticket for the 14.2 floor.

An Intel slice doubles the macOS build's time and roughly doubles the program's size,
for Macs no player of ours is to have.

**From 4202 (done):** the ports matrix is off on pull requests (`ci.yml` calls `sound-parity.yml` with `ports: ${{ github.event_name != 'pull_request' }}`), so removing the Intel leg leaves one leg, for pushes.

## Nick input

None: the decision of 2026-11-29 settles it.

## Scope

**In:**
- `shuyi export macos` builds `aarch64-apple-darwin` alone: no `lipo`, the one slice
  is the program. A missing target's message names that one target. The `.app`'s
  `Info.plist` gets `LSMinimumSystemVersion` 14.2 and, if export sets a deployment
  target, `MACOSX_DEPLOYMENT_TARGET` 14.2, so a Mac too old says so instead of a
  dyld error. Check that a game with quad-snd alone builds with that target.
- Both export workflows (the engine's and the template's) add the one target.
- `tools/export-check/check.sh`, which the macOS export job runs through `ci.sh`,
  asks for an `arm64` slice and no longer for an `x86_64` one (its header comment
  too), in the same PR as the export change: today it fails a program without an
  `x86_64` slice, so the job would go red.
- `sound-macos` runs on `macos-15` alone, builds the probe for `aarch64-apple-darwin`
  alone, and keeps `mac-floor.sh --expect 14.2`; its comment says 14.2 is the floor by
  the decision, not a ticket's to lift.
- The release drops the `x86_64-apple-darwin` `shuyi`; the install scripts refuse an
  Intel Mac with a message naming Apple silicon, rather than downloading nothing.
- `docs/targets/desktop.md` names the floor: Apple silicon, macOS 14.2 and later. The
  book's page, the skill pack's `shuyi-ship` and `docs/releasing.md` follow. ADR-0142
  gets a line saying the floor is Nick's (decision of 2026-11-29), and
  `mac-floor.sh`'s message names ADR-0142 and the decision.

**Out (do not do):**
- Any change to Linux's or Windows' architectures (3071 is Linux on Arm).
- Signing or notarization (3051). **Either order with 3051 and 3071:** 3051 signs
  after `lipo` only while the export still runs it, and 3071's package check reads a
  fat program's slices or the one slice this ticket leaves.

## Implementation steps

1. `crates/cli/src/export/desktop.rs`: one triple for `macos`, the `lipo` step gone,
   the `.app`'s minimum version; update `crates/cli/src/export/tests.rs`.
2. `tools/export-check/check.sh`'s macOS slices, the two `export.yml` workflows,
   `sound-parity.yml`'s `sound-macos`, and `binaries.yml`.
3. The install scripts' macOS branch.
4. The docs above, ADR-0142's line and `mac-floor.sh`'s message.

## Acceptance criteria

- [ ] `shuyi export macos` makes an `.app` whose program is one `arm64` slice
      (`lipo -archs`), with `LSMinimumSystemVersion` 14.2, and the export test says so.
- [ ] No workflow builds or runs anything for `x86_64-apple-darwin` or on an Intel
      runner, no check asks for an `x86_64` slice (`tools/export-check/check.sh`),
      and no doc says Intel Macs are supported.
- [ ] `docs/targets/desktop.md` names Apple silicon and macOS 14.2 as the floor.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the export's macOS plan has one triple and the plist's minimum version.
- Integration: CI's macOS export job and `sound-macos` pass on Apple silicon alone.

## Completion notes

*(Filled in by the session that completes the ticket.)*
