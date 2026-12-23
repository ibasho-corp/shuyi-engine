---
id: "4576"
title: "Codex finds a new game's skills by itself: shuyi new, add and skills write a loader for each in .agents/skills"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2578"]
nick_input: none
completed:
---

# 4576 — Codex finds a game's skills

## Context

Found by the audit of 2026-12-22, by reading.

A new game holds the engine's skill pack in `.claude/skills/` alone:
`with_skills` (`crates/cli/src/template/compose.rs:1094`) and
`catalog::copy_skill` (`crates/cli/src/catalog.rs:583`) write to
`catalog::SKILLS` and nowhere else. Codex looks for skills in
`.agents/skills/` (its documentation, as
[ADR-0064](../../docs/adr/0064-portable-agent-workflows.md) links it; the
worker reads it again on the day). So in Codex a game's list of skills is
empty, and no skill starts by its description.

It isn't blind: Codex reads the game's `AGENTS.md`, whose *Which skill for
what* maps each task to its skill and says to read it in
`.claude/skills/`. What it misses is a skill that starts by itself, and
the skill of a module `shuyi add` turned on, which that map doesn't name.

The engine met the same problem with its own skills and solved it with
loaders: `scripts/sync-agent-skills.ps1` writes one small `SKILL.md` for
each skill in `.agents/skills/`, with the same frontmatter and one
paragraph that points at the shared file. ADR-0064 says that decision
didn't add Codex support to the game generator. 3434 (done) kept the
game's copies because "Codex and harnesses without the extension read only
the folder", which doesn't hold for `.claude/skills/`.

## Nick input

None.

## Scope

**In:**
- **`Skill::loader() -> String`** (`crates/cli/src/skills.rs`): the
  skill's frontmatter with `<` and `>` taken out of its description
  (Codex's check refuses them), then a paragraph that says to read
  `../../../.claude/skills/<name>/SKILL.md` and to resolve its links from
  there. The text follows the script's.
- **`shuyi new`** writes `.agents/skills/<name>/SKILL.md` for each skill it
  copies.
- **`shuyi add`** writes the loader beside the module's skill. A loader it
  can't write is a line in `limits`, never a failure: `add` has changed
  `Cargo.toml` by then, and a sandbox may keep `.agents` read-only. With no
  `.claude/skills/`, it writes none.
- **`shuyi skills` and `--check`** (2578): a loader for each wanted skill,
  compared as the copies are. A `shuyi-*` loader whose skill is gone goes
  too. A game's own skill, whose folder isn't named `shuyi-*`, gets a
  loader only when its folder in `.agents/skills/` holds one with our
  marker line. Every other file there is the game's.
- **What it says:** `skills/README.md` (*In a new game*), the template's
  `AGENTS.md` (the same number of bytes or fewer, `tools/context-budget.ron`
  caps it), `docs/contract.md` (`new`, `add`), the book's section on
  skills, and one line in ADR-0064 through the `write-adr` skill's rule for
  amendments.
- `Behaviour:` lines for `new` and `add`: the new files.

**Out (do not do):**
- A second copy of any skill's text. A loader is a pointer.
- Links in place of files (ADR-0064 says why).
- Gemini, or any harness that isn't one of the three Nick named
  (`D-2026-11-28.36`).
- Replacing `scripts/sync-agent-skills.ps1` for the engine's own skills.

## Implementation steps

1. Read Codex's page on skills on the day: the folder, the limits on a
   description, whether a second folder is read too. If it reads
   `.claude/skills/` by then, stop, and close this ticket with that.
2. **Check Cursor.** It is said to read both folders. Open a game with
   both in it and see whether each skill is listed twice. If it is, write
   the loaders only when `new`'s `agent` answer or a flag asks for Codex,
   and say so in the notes.
3. `Skill::loader` with its tests, then the three writers.
4. Bless `plans.golden`, and what else a new file of a game changes
   (`cargo xtask skill-examples`).
5. The docs.

## Acceptance criteria

- [ ] A game fresh from `shuyi new` has one loader for each folder of
      `.claude/skills/`, with the same `name` and a description without
      `<` or `>`, and each loader's link leads to a file.
- [ ] `shuyi add net` writes the skill and its loader. With
      `.agents/skills` made read-only, it still answers `ok`, and a limit
      names the file.
- [ ] `shuyi skills --check` passes on a new game, and fails naming the
      loader when it is edited, missing, or left over from a skill that is
      gone; `shuyi skills` then makes it pass.
- [ ] A game's own `.agents/skills/mine/SKILL.md` stays byte for byte.
- [ ] A loader is at most 1,500 bytes (a test over the pack).
- [ ] The notes say what Codex lists in a new game, before and after, or
      that no Codex session was at hand, and what Cursor lists.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `loader` on a description with angle brackets and on one written
  over several lines; the check's cases.
- Integration: a composed game's loaders (`crates/cli/src/template/tests.rs`),
  `add` on it, and the binary's `skills --check`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
