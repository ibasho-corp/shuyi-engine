---
id: "3278"
title: "2D global illumination by radiance cascades on the wgpu renderer: emissive and occluding sprites from the scene, a quality setting per target, and the raster's reference"
type: research
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2328", "3325"]
nick_input: none
completed:
---

# 3278 — 2D global illumination by radiance cascades

**Parked** with the 2D effects (2326–2328): it starts when 3325 and 2328 are
unparked and done.

## Context

Arcane lights its 2D scenes with radiance cascades (`core/src/renderer/radiance.rs`,
`shaders/radiance.wgsl`: emissives, occluders, 4 cascades, `setGIQuality`;
`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.6). Shuyi plans point and ambient lights (2328) and
ray tracing for PCs only (2911); nothing plans 2D GI. Light is a look: the
skin paints it from plain-data emitters and occluders in the scene (AGENTS.md
rule 9), and floats on the GPU never reach the rules (rule 5).

## Nick input

None once unparked.

## Scope

**In:** research and a working prototype on `shuyi-gpu` (3325): emitters and
occluders as scene data beside 2328's lights; the cascade count and
resolution as a per-target profile field (none on the Playdate, the GBA or
the text console, where it is refused by `check --target`); a CPU reference
in the raster at low resolution so `frame-png` and the window can be compared
within a stated tolerance (2018's render card); an ADR and the build ticket.

**Out:** 3D GI (3118); shadows from 3D meshes.

**Estimated size:** about 900 lines (prototype 500, tests 200, ADR and docs 200).

## Implementation steps

1. Read ADR-0136, 2326–2328 and 2911.
2. Prototype on `shuyi-gpu`; measure cost per target class.
3. The CPU reference and its tolerance; the ADR; the build ticket.

## Acceptance criteria

- [ ] An ADR chooses the method and its targets, with measured frame times.
- [ ] The build ticket is written (write-ticket) and parked with this one.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The prototype's window frame against the CPU reference within the ADR's tolerance.

## Completion notes
