---
id: "2936"
title: "Research: what agents get from Talos, Unity, Unreal, Godot, GDevelop, Bevy and ThreeNative today, each read at its source, and a ticket for each gap"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2936 — Research: what agents get from Talos, Unity, Unreal, Godot, GDevelop, Bevy and ThreeNative today, each read at its source, and a ticket for each gap

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): from an outside review Nick asked for; at the back of the release.

## Context

An outside review Nick asked for (2026-12-31) compared Shuyi with other
engines and found our own comparison out of date. It is, in part:
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md)
was written on 2026-12-21. Read again on 2026-12-31:

- **Determinism.** The report says of Talos that whether its simulation
  agrees across PCs is "not checked yet". `talosengine.ai/faq` now says the
  same inputs give the same simulation on Windows, macOS, Linux and the
  web. `talosengine.ai/determinism` limits it: the nightly check is seven
  scenes of ten seconds on Windows and Linux; macOS and the web aren't in
  the nightly check; a recording plays only on its own engine version;
  floats or fixed point isn't said.
- **Version and editor.** The FAQ names 0.9.0, an editor on Windows and
  Linux, and Android as experimental.
- **Unity and Unreal.** `aigamer.gg/guides/ai-game-engines` (updated
  2026-12-29) says Unity has a free official plugin, CLI and MCP server for
  outside agents, and that Unreal 5.9's MCP server starts with the editor.
  That page is second hand: read the makers' own.
- **Godot.** The same page finds agent support made by the community only.
- **GDevelop.** The release notes of 5.6.286 announce an experimental MCP
  link for an outside agent, and more reliable gameplay tests.
- **Bevy.** 0.20 came out on 2026-10-08 (`bevy.org/news`).

**What it is for:** the gaps, so that we know what to build. It is no text
for a visitor. Nick's rule holds (`docs/decisions.md`, 2026-11-28): Shuyi is
assumed to be ahead in nothing. "Ahead" needs a test or a line of code here
and the other's source read the same day.

## Nick input

None.

## Scope

**In:**
- A report, `docs/research/2936-agent-support-again.md`: for each engine,
  what an agent gets (how it connects, what it can do, what checks its
  work, what it costs, what runs without a display, what is marked
  experimental), each with its address and the day it was read.
- The engines: Talos, Unity, Unreal, Godot, GDevelop, Bevy, and ThreeNative
  (`github.com/ThreeNativeHQ/threenative-engine`; the review says it has
  physics and playtests on real builds, which wasn't checked).
- **Determinism, side by side:** what each claims, what each checks, on
  which systems and how often; and the same for Shuyi, from CI's
  `determinism` job and the golden tables, with what they don't cover.
- **One line in 2934's report,** under its title, that sends the reader to
  the newer one for what changed. Nothing else in it changes.
- **A ticket for each gap** that has none (`write-ticket`), and the new
  evidence in the ones that exist: 4064 (a check on each write), 2163, 3479,
  3485 and 4065 (a playtester with a goal), 2506 (the editor).

**Out (do not do):**
- Installing or running another engine. Reading the source code of a
  project under a copyleft license (`AGENTS.md` rule 7).
- A page on the website, and any word on how widely an engine is used.
- A PR or an issue on another project (rule 12).

## Implementation steps

1. Read 2934's report and list each statement about these engines.
2. Read each maker's own pages on the day, and mark each statement as
   true, changed or not found.
3. Write the report, then the tickets.

## Acceptance criteria

- [ ] Each statement about another engine has an address and a date, and
      names who claims it.
- [ ] The report says of each engine what couldn't be checked.
- [ ] Each gap names a ticket that is open, or the decision that rules it
      out.
- [ ] "Ahead" stands nowhere without a test or a file of this repository
      beside it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` passes locally.

## Tests required

None (a report). `cargo xtask check-links` passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
