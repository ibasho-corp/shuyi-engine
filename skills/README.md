# Shuyi Engine's skill pack

Skills that teach a coding agent to make games on Shuyi Engine, in the
open [Agent Skills](https://agentskills.io) format. Each skill is a folder:

- `SKILL.md`: when to use it and when not to, the steps, the engine's
  tools it calls (`cargo shuyi <command>`, or the MCP server's tools),
  and what to do on each problem code an answer gives;
- `example.ron`: its worked example, a script of the tools' commands
  (`cargo shuyi` commands, the MCP server's session tools in an `Mcp`
  step, and `git` in a `Git` step) that CI runs on a game fresh from
  `shuyi new`. If the example fails, the skill is wrong. A skill that teaches what the engine doesn't have yet
  says so, and has none;
- sometimes `example/` (the files its example writes into the game) and
  `references/` (detail an agent reads when it needs it).

## Getting them

- **To read:** each skill is also a page of the website's
  [How-to](https://shuyi.dev/learn/how-to/), written from its `SKILL.md`
  at each build, for a person to follow by hand.
- **In a new game:** `shuyi new` copies the pack into the game's
  `.claude/skills/`, all but the skills of the engine's modules it leaves
  off. `shuyi
  add <module>` copies a module's skill when it turns the module on.
- **After the engine moves:** `cargo shuyi skills` writes the game's
  `.claude/skills/shuyi-*` again from the pinned engine's pack, and leaves
  the game's own skills alone. `cargo shuyi skills --check` names each
  difference and writes nothing; a new game's CI runs it.
- **As a Claude Code plugin:** this repository is a plugin marketplace
  (`.claude-plugin/marketplace.json`), and its plugin is this folder:

  ```text
  /plugin marketplace add ibasho-corp/shuyi-engine
  /plugin install shuyi@shuyi-engine
  ```

- **With another agent:** each skill is a `skills/<name>/SKILL.md`
  folder at this repository's root, the layout skill installers read.
  Copy the folders you want into your agent's skills folder.
- **From the MCP server:** `shuyi mcp` serves the pack it was built with
  through MCP's skills extension, so a game's agent also gets the skills
  of the engine the game pins (`shuyi:shuyi-input` in Claude Code),
  beside the game's own copy (`docs/contract.md`, *The MCP server*).

## Checking them

```bash
cargo shuyi check-skills skills
cargo xtask skill-examples
```

`check-skills` checks each skill's frontmatter, that every `shuyi`
command it names exists, that every file it links is in the pack, its
length, its worked example (or what it waits for), and that every
problem code it names is in `shuyi explain`'s table. A game checks its
skills the same way: `cargo shuyi check-skills .claude/skills`. Only a
skill of this pack needs a worked example. A game's own skill (one this
pack doesn't name) teaches the game's own workflow, so nothing of it
runs on a new game, and every other check still holds for it.
`skill-examples` runs each worked example on a new game.

## The skills

- Starting and checking: [`shuyi-new-game`](shuyi-new-game/SKILL.md),
  [`shuyi-gates`](shuyi-gates/SKILL.md),
  [`shuyi-worktrees`](shuyi-worktrees/SKILL.md) (a new worktree's first
  build seeded, the idle ones' caches trimmed).
- Building the game: [`shuyi-input`](shuyi-input/SKILL.md),
  [`shuyi-screen`](shuyi-screen/SKILL.md),
  [`shuyi-stage-grid`](shuyi-stage-grid/SKILL.md),
  [`shuyi-stage-field`](shuyi-stage-field/SKILL.md),
  [`shuyi-import-art`](shuyi-import-art/SKILL.md),
  [`shuyi-animate`](shuyi-animate/SKILL.md),
  [`shuyi-cinematic`](shuyi-cinematic/SKILL.md),
  [`shuyi-dialogue`](shuyi-dialogue/SKILL.md),
  [`shuyi-private-files`](shuyi-private-files/SKILL.md) (the files kept
  in a private repository).
- Testing and tuning: [`shuyi-test`](shuyi-test/SKILL.md),
  [`shuyi-debug-replay`](shuyi-debug-replay/SKILL.md),
  [`shuyi-perf`](shuyi-perf/SKILL.md),
  [`shuyi-balance-bots`](shuyi-balance-bots/SKILL.md).
- Shipping: [`shuyi-ship`](shuyi-ship/SKILL.md).
- A module's: [`shuyi-net`](shuyi-net/SKILL.md), online play;
  [`shuyi-procgen`](shuyi-procgen/SKILL.md), maps made from a seed.

Each skill's description, in its frontmatter, opens with when to use it
(`Use when …`), then one clause of what it covers, then when not
(`Not for …`), in at most 350 characters: a harness may cut a longer one
in its list of skills, and an agent picks a skill from that list. What
the skill covers in full is in its body. `shuyi check-skills` fails a
description of this pack that keeps neither rule, and warns about one of
a game's own skills.
