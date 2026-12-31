---
id: "3485"
title: "The shuyi-playtest-agent skill: an agent plays the game as a player, every verdict an engine answer it saved, and a change kept only when it is not worse, tried in a throwaway worktree"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3475", "3481"]
nick_input: none
completed:
---

# 3485 — The playtest agent skill

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It names the gap: Talos' FAQ (`talosengine.ai/faq`, read 2026-12-31) says a built-in playtester plays toward goals and reports where it got stuck.

## Context

Found by the 2026-11-28 comparison:
- VibeGame's `player` agent owns runtime verification, with state
  assertions, screenshots and traces, and its evidence saved to a task
  folder.
- Vitric has optional LLM playtesters for clarity and continuity.
- Wanaka's self-playtest loop rolls back a change that makes play worse.
- Roblox's playtest subagent "can report Pass when other evidence shows
  a failure".

Shuyi's skills teach the tools (`shuyi-test`, `shuyi-balance-bots`).
None teaches an agent to **play** the game as a player would and report
honestly.

Here the engine makes honesty structural:
- every verdict in the report is an engine answer saved to a file
  (`verify`, `playtest`, `monkey`), never the agent's reading;
- the agent's own judgement (is it clear? is it fun?) is marked as
  opinion, beside frames it saved.

It costs nothing: it runs in the user's own agent (Q2 covers CI).

## Nick input

None.

## Scope

**In:**
- `skills/shuyi-playtest-agent/SKILL.md` (shipped skill, MIT OR
  Apache-2.0, in `skills/README.md`'s list):
  1. Read `cargo shuyi verify --guide` (3475).
  2. Play through MCP (`start`, `step` with 3472's holds when done,
     `frame_png`, `scene`, `events`), saving each answer's JSON and
     frames under `target/playtest-agent/<date>/`.
  3. Write `report.md`:
     - **Verdicts**: each is the name of a saved answer whose `ok` it
       quotes;
     - **Observations**: clarity, continuity, feel, each citing a saved
       frame;
     - **New scenarios**: each found bug turned into a `play.ron`
       scenario that fails now.
  4. **Never** "pass" without an answer saying `ok: true`, and never on
     an answer whose `limits` name the thing checked.
  5. **The change loop**: make each candidate change in a new worktree
     (`skills/shuyi-worktrees`), run `verify` (which replays the winning
     records too when 3477 is done), `monkey` (when 3479 is done) and
     `playtest --against <report> --fail-worse` (3481), the baseline
     report written with `--report` in the user's checkout before the
     worktree is made, never `last`: the history is under `target/`,
     which a new worktree lacks. Merge it back only when all pass.
     Nothing is reset or deleted in the user's own checkout.
- A worked example (`example.ron`) on a new grid game, run by
  `check-skills`: a planted bug, the scenario it becomes, the worse
  change refused.
- The template copies it into a new game's `.claude/skills/` as the
  other skills.

**Out (do not do):**
- Running an LLM in CI (Q2).
- New contract operations: this skill uses the existing ones.

## Implementation steps

1. Read `skills/shuyi-test`, `skills/shuyi-balance-bots`,
   `skills/shuyi-worktrees` and `skills/README.md`.
2. Write the skill and its example; run `cargo xtask check-skills` and
   the skill sync.

## Acceptance criteria

- [ ] `check-skills` runs the example: the planted bug's scenario fails
      before the fix and passes after; the worse change's
      `playtest --against <report> --fail-worse` is not ok.
- [ ] The skill names only commands `shuyi` has.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: the skill's example under `check-skills`.

## Completion notes
