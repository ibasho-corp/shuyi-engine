---
id: "3496"
title: "Remix a game: `shuyi new <dir> --from <git url or folder>` starts a game from another Shuyi game at a revision, with a new identity, its licenses and credits kept, and where it came from recorded"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3496 — Remix a game

## Context

Wanaka ("play published worlds and remix them", `docs/research/2924-agentic-engines.md` (Part 2, Wanaka) row 31)
and Rosebud (remix others' games, `docs/research/2924-agentic-engines.md` (Part 3, the field) §8) use remix as
their distribution loop. `shuyi new` makes a game only from the engine's own
template (`crates/cli/src/contract/new.rs`, `templates/shuyi-default`). A
developer can `git clone` another game, but then the copy keeps the other
game's id, name, version, save folder and release variables, and nothing
checks that its license lets it be remixed or keeps its credits.

## Nick input

None. Whether a game may be remixed is its author's license, read from the
game.

## Scope

**In:**
- `shuyi new <dir> --from <git url | folder> [--rev <rev>] [--id <id>] [--name <name>]`:
  - clones (`git clone --depth 1`, then `--rev`) or copies the folder, without
    its `.git`, `target/`, `dist/` and `private/` (ADR-0111's private files
    never travel);
  - refuses (`SH1002`) a source with no `shuyi.ron`, and one with no license
    file at its root (`LICENSE*`, `COPYING*`), naming why: no license means no
    permission to remix;
  - writes a new identity in `shuyi.ron` (`app.id`, `app.name`,
    `app.version` 0.1.0; 3048's fields), asks the save folder again (3430),
    and adds `remixed_from: (url, rev)`;
  - keeps every license file, `THIRD_PARTY_ASSETS.md` and the credits
    (2223), and adds the source game itself as a credit line;
  - runs `check` and answers its result, as `new` does today;
- the answer lists what was renamed, what was kept and the license found
  (its SPDX id when the file is a known text, else "unknown").
- The web shell's page links the source when `shuyi.ron` names
  `app.source`. **From 3354 (done):** add the link beside the title and
  icons: `%ICONS%` in `crates/cli/web/index.html`, filled by
  `crates/cli/src/web.rs`.
- The `shuyi-new-game` skill: "Start from another game".

**Out (do not do):**
- A gallery of games to remix (Q11).
- Merging later changes from the source (git's job).

## Implementation steps

1. Read `crates/cli/src/contract/new.rs` and `new/wizard`, `repos`, 3048's
   identity code and 3430's save-folder question.
2. The source fetch through the runner the tests fake; the copy with its
   exclusions.
3. The identity rewrite with `ron`, keeping the file's layout where the
   project already does so.
4. The license and credits rules; the answer; docs and skill.

## Acceptance criteria

- [ ] `--from examples/snake` makes a game that builds and passes `check`,
      with a new id and `remixed_from` set.
- [ ] A source without a license file is refused before anything is written.
- [ ] `private/` and `.git` are never copied.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the exclusions; the identity rewrite.
- Integration: from a folder fixture; from a local bare git repository at a rev.

## Completion notes
