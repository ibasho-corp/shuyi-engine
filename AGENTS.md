# AGENTS.md

How to work on Shuyi Engine. This applies to people and coding agents
alike; Claude Code reads it through `CLAUDE.md`.

Shuyi Engine is an open-source 2D game engine in Rust (MIT OR Apache-2.0).
It is carved out of the game **Visions of Shuyi**
(`github.com/ibasho-corp/visions-of-shuyi`), a paid, proprietary game. That
game stays the engine's first user. Read [`README.md`](README.md), then
[`docs/ROADMAP.md`](docs/ROADMAP.md).

Where each kind of fact is written, and what each task reads first, is in
[`docs/README.md`](docs/README.md), the docs map (the `document` skill).

## Shared instructions and skills

`AGENTS.md` is the shared instruction source. `CLAUDE.md` imports it for
Claude Code; Codex reads it directly. Use the same rules with any model.
Each ticket names its Claude/OpenAI model pair on the `model` line
(`tickets/README.md`). Choose the member for the current harness; effort
is separate. Opus pairs with Sol; Fable pairs with Astra.

The portable workflows and their resources live in `.claude/skills/` for
compatibility with existing links and the pinned engine skill-pack updater.
Codex discovers `.agents/skills/` loaders that read those same workflows.
Edit the shared source, then run `pwsh -File scripts/sync-agent-skills.ps1`;
`-Check` verifies that every loader is current. Run it after updating the
engine skill pack too. These are regular tracked files: no symlinks or
Windows administrator rights are needed. A new chat may be needed to
discover newly added skills.

Use the current harness's tools for questions, plans, shell commands and
optional delegation; a named tool in a workflow describes an operation,
not a requirement to change harnesses. If a tool is unavailable, use an
equivalent operation while preserving the checks and authorization rules.
Harness-specific hooks do not run everywhere: execute the workflow's
required checks explicitly. Do not alter another harness's settings to
make a shared instruction work.

Each harness's shared settings for this repository are tracked:
`.mcp.json` and `.claude/settings.json` for Claude Code, and
`.codex/config.toml` for Codex (the same `shuyi` MCP server, and the
timeout its first build needs). One machine's settings stay out:
`.claude/settings.local.json`, or Codex's `~/.codex/config.toml`. A merge
commit brings no file of its own: `cargo xtask check-merges` fails one
that changes more than resolving its parents needs (ticket 2065).

## Who decides what

- **Nick (owner)** decides the product: the name, the license, when
  things go public, who may contribute, which parked work starts, and
  anything that changes what the game gets. He does **not** review code
  and doesn't want technical questions. Ask him product questions with
  the `ask-nick` skill. His answers are in
  [`docs/decisions.md`](docs/decisions.md).
- **The coding agent** decides everything technical and records significant
  choices as ADRs in `docs/adr/` (the `write-adr` skill).

## Hard rules

1. **Work one ticket at a time** from `tickets/open/`, with the
   `work-ticket` skill. One ticket = one branch = one PR. The PR moves the
   ticket to `tickets/done/`. Two exceptions, each one PR:
   - a GitHub issue labelled `sonar`, filed weekly from SonarCloud and
     fixed with the `sonar-fix` skill
     ([ADR-0017](docs/adr/0017-sonar-backlog-becomes-batched-github-issues.md));
   - a Dependabot PR, or a GitHub issue labelled `advisory` from the
     weekly advisory check, worked with the `dependency-upkeep` skill
     ([ADR-0037](docs/adr/0037-dependency-upkeep-dependabot-a-weekly-advisory-check-workflow-audits-and-bot-work-as-its-own-ticket.md)).
   A post for the website's News is Nick's content, not engine work: a
   `Post: …` PR with no ticket (the `write-post` skill, ticket 2805).
2. **No unticketed work.** Found something else to do? Write a ticket
   (`write-ticket` skill).
3. **Parked tickets stay parked.** A ticket whose title starts with
   `Parked:` is not started until Nick unparks it ([`docs/ROADMAP.md`](docs/ROADMAP.md)).
4. **Nothing of the game in the engine.** No game crate, no file from the
   game's `assets/`, no class, character, story, map or bought art, and no
   game-specific rule. The game uses the engine like any other game would.
   When unsure whether something is engine or game, it is game.
5. **Respect the layers** ([ADR-0002](docs/adr/0002-inherited-rules-layers-determinism-skins-actions-tests-licenses.md)):
   - the core is pure and deterministic (no I/O, no clock, no floats in a
     simulation);
   - state changes only through commands (turn games) or inputs per step
     (tick games);
   - a screen asks where it runs through `ctx.platform`, never a
     `cfg!`, and the rules never read it ([ADR-0060](docs/adr/0060-platform-facts-at-run-time-read-from-the-targets-profile-handed-through-setup-and-read-by-screens-never-by-rules.md));
   - only platform backends touch windows, files, audio devices and
     the clock: `shuyi-app` (macroquad), and later `shuyi-playdate`,
     `shuyi-gba`, `shuyi-nds` and private console backends ([ADR-0008](docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)).
   - [`tools/layers.ron`](tools/layers.ron) holds the layers as data, and
     `cargo xtask check-layers` checks them ([ADR-0032](docs/adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md)).
     A new engine crate, engine edge or outside crate of a pure crate adds
     its line there in the same PR.
6. **Tests are the review.** Run the `run-gates` skill before pushing:
   locally `cargo xtask gates --fast` plus clippy and the tests of the
   crates the diff touches; the full `cargo xtask gates` is CI's, and a
   slow gate runs locally only to reproduce a CI failure on it
   ([ADR-0166](docs/adr/0166-fast-gates-locally-the-full-gates-in-ci.md)).
   Never weaken a gate to pass it. CI also measures coverage, scans
   with SonarCloud, audits the workflows with zizmor and the code with
   CodeQL; a zizmor finding wrong here goes in `.github/zizmor.yml` with
   why. A Sonar finding is argued with in
   `tools/sonar-triage/policy.jsonc`, never with `// NOSONAR` or
   `#[allow]` (the `sonar-triage` skill). CodeRabbit reviews each PR
   (`.coderabbit.yaml`, [ADR-0174](docs/adr/0174-coderabbit-reviews-every-pr-as-advice.md));
   its comments are advice, answered as the `work-ticket` skill's §6
   says, and never a reason to weaken a gate.
7. **Licenses.** The engine is MIT OR Apache-2.0. Ship only
   dependencies and assets under the permissive licenses in ADR-0002 §8:
   no GPL, LGPL, MPL or copyleft, nothing non-commercial, nothing that
   costs money. Watch default features that pull in denied code
   (ADR-0004 §7). Every non-crate asset goes in `THIRD_PARTY_ASSETS.md`
   once one exists.
8. **Never hard-code a key.** Engine code and games react to actions, and
   text names keys through the player's keymap (`input-actions` skill).
9. **Graphics are a skin.** Logic builds plain-data views and scenes, and a
   skin paints them. Tests of what happened read the scene or the state;
   only tests of a look read cells, colors and sprite items.
10. **Formats are plugins** ([ADR-0007](docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)).
    An asset kind is never tied to one file format. Standard formats always
    load. Our text formats stay the source of truth, and an optimized format
    is derived from them and tested equal.
11. **Never write a bare `@word` on GitHub** (PR title or body, commit
    message, comment, release notes). GitHub turns it into a mention of
    that user. Put it in backticks or drop the `@`.
12. **Never open a PR or an issue on another project** ([decision of 2026-11-10](docs/decisions.md#2026-11-10-no-prs-or-issues-on-other-projects)).
    A bug in a dependency is fixed or worked around here, in this
    repository, and stays so until a release of the dependency fixes it
    on its own. No ticket plans a PR or an issue upstream, or waits on
    one.
13. **An optional dependency that makes games bigger is a toggle**
    ([decision of 2026-11-24](docs/decisions.md#2026-11-24-an-optional-dependency-that-makes-games-bigger-is-a-toggle)).
    A new dependency a game doesn't strictly need, and that adds to a
    shipped game's size, comes behind a cargo feature a game can turn
    off. The ticket says its default and how much bigger a game gets.
14. **A fixed problem stays fixed** (ticket 3574). A fix covers the
    problem's whole class (every writer, thread, test or path of its
    kind), not the one instance that failed, and leaves a guard that
    fails when it comes back: a test, a `cargo xtask` check, a lint.
    A sentence in a skill or the notes is not a guard. A fixed bug's
    completion notes name it on a `Guard:` line, which the ticket lint
    asks for (the `work-ticket` skill, §3 and §5). A bug that was fixed
    before names the ticket whose fix didn't hold (`write-ticket`).

## Working with the game repository

- The engine's code was carved in the game repository's `engine/` folder
  (game tickets 1102–1118 and 1154) and moved here with its history (game
  ticket 1131). [`docs/carve.md`](docs/carve.md) says what came from where.
- The game depends on this repository by a pinned git revision (its
  `shuyi-engine.rev`). A game change that needs an engine change is an
  engine PR here first, then a game PR that moves the pin. The game's
  `cargo xtask engine` checks this repository out inside the game at the
  pin, so one working copy edits both while the change is made.
- A change here must not break the game at its next pin bump: when an
  API changes, write a `Breaking:` line in the ticket's completion notes
  (CI's `api` job finds the change, [ADR-0038](docs/adr/0038-the-public-api-gate-a-listing-diff-and-semver-checks-on-every-pr-and-a-breaking-line-for-each-break.md)),
  and the game's PR that moves the pin follows it.
- Ticket ids:
  - `1119`–`1150` moved here from the game repository and kept their
    numbers.
  - New engine tickets use `2001` and up (blocks in
    [`tickets/README.md`](tickets/README.md)).
  - Any other four-digit id in the text is a game ticket.
  - In `blocked_by`, a game ticket is written `"game#NNNN"`. The game
    writes this repository's tickets `"engine#NNNN"`.
- A request from the game becomes a ticket here as the `write-ticket`
  skill's "A request from the game" says. The game's half of the process
  is its `engine-change` skill
  (`github.com/ibasho-corp/visions-of-shuyi/blob/main/.claude/skills/engine-change/SKILL.md`).
- ADRs: "ADR-NNNN" means this repository's. "game ADR-NNNN" means the
  game's (`github.com/ibasho-corp/visions-of-shuyi/tree/main/docs/adr`).
- The study behind all of this: the game repository's
  `docs/engine/feasibility.md` (the report to Nick) and
  `docs/engine/boundary.md` (every module of the game, engine or game).

### Sibling repositories

[ADR-0210](docs/adr/0210-shuyi-crew-lives-outside-the-engine.md),
[ADR-0214](docs/adr/0214-crew-develops-the-engine.md),
[decision of 2026-12-12](docs/decisions.md#2026-12-12-shuyi-crew-is-required-to-develop-the-engine-and-the-game-and-optional-to-use-the-engine).

- **Shuyi Crew** (the orchestrator: the planner, live state, landing,
  `status`, context packs, the conductor) and **Shuyi Studio** (the
  plugins and hooks that turn a harness into the studio's one pane) live
  in `github.com/ibasho-corp/shuyi-crew`. They are Nick's and free, like
  the engine, and serve any repository.
- **The rule: Shuyi Crew is required to develop the engine, and optional
  to use it.** The engine's gates, CI jobs, git hooks, tracked harness
  hooks and the skills that work its tickets (`.claude/skills/`) may run
  it. What the engine ships never names or needs it: its crates but
  `xtask` (the `shuyi` command and its MCP server included), `templates/`
  and the skill pack in `skills/`, where a step names it only when it
  opens "If Shuyi Crew is installed," and says nothing of what to do
  without it (a game's developer may take it as a pass-through).
  `cargo xtask check-siblings` (in `gates --fast`) holds the shipped
  side.
- **A pinned Shuyi Crew is part of the setup.** `shuyi-crew.rev` pins a
  Shuyi Crew revision for now, run as a program with no Cargo edge
  (`cargo xtask crew`, *Environment*), on the engine's profile,
  `shuyi-crew.ron`; CI's `crew` job runs it, and a pin moves by a
  `Crew pin:` PR ([`docs/crew-pins.md`](docs/crew-pins.md)). Once Shuyi
  Crew ships versions it becomes a version in `crates/xtask/Cargo.toml`
  (3775, [decision of 2026-12-12](docs/decisions.md#2026-12-12-the-engine-pins-shuyi-crew-by-revision-until-it-ships-versions)).
- Their tickets are written `crew#NNNN` here, and may go in
  `blocked_by`: done when Shuyi Crew's `main` has them in
  `tickets/done/`, read with `gh` as a `game#` id is. The tickets that
  moved there kept their numbers and are listed in
  `tools/moved-tickets.ron`; an open engine ticket writes them
  `crew#NNNN`, and the ticket lint fails a bare one.
- Shuyi Crew reaches the engine through commands the engine owns
  (`cargo xtask tickets ready|footprint|conflicts|doubt`, `cargo xtask
  next-id`), whose answers are versioned as
  [`docs/ticket-commands.md`](docs/ticket-commands.md) says: a break
  raises a command's version and needs a `Ticket commands:` line
  (ADR-0211). A request from Shuyi Crew becomes a ticket here, as a
  request from the game does (the `write-ticket` skill).
- Rule 12 is about other people's projects, not ours: a ticket may say
  what Shuyi Crew should change, and wait on its ticket there
  (`crew#NNNN` in `blocked_by`).

## Environment

- Nick's machine: Windows 11, Rust with the **GNU** host toolchain; **no
  MSVC**. Never require MSVC locally; CI may use MSVC on GitHub runners.
- Local builds need MSYS2's mingw-w64 toolchain (`winget install -e --id
  MSYS2.MSYS2`, then `pacman -S mingw-w64-x86_64-gcc
  mingw-w64-x86_64-lld`), on `PATH` as `C:\msys64\mingw64\bin`. The
  engine links that target with lld (`.cargo/config.toml`, ticket 3980);
  `shuyi doctor` says when it is missing.
- Use `cargo install --locked <tool>`; `cargo-binstall` doesn't build
  there.
- On Linux, in a dev container or in a cloud agent's container, `bash
  scripts/setup-linux.sh` installs the C linker, `pkg-config`, the
  system libraries and the pinned Rust, and `shuyi doctor` checks the
  same list.
- Install the pinned Shuyi Crew once per clone, and again after a pin
  moves: `cargo xtask crew` builds it into `target/shuyi-crew/<rev>/`
  and prints the program's path; `cargo xtask crew --check` says
  whether the installed one is the pin's ([`docs/crew-pins.md`](docs/crew-pins.md)).
- Set git's hooks once per clone: `git config core.hooksPath
  scripts/git-hooks` (`setup-linux.sh` does it on Linux). Its pre-push
  hook refuses a forced update of any branch and the deletion of `main`
  (ticket 3741), runs `cargo xtask gates --fast` (fmt, typos, the ticket
  lint, the engine lint) and `cargo xtask check-merges`, and refuses a
  push that fails one; git runs it, whatever the harness. On a branch
  that names no ticket it then notes the titles the PR may take
  (`cargo xtask pr-title --note`, ticket 3918). A
  work-in-progress push of an open ticket's branch is `SHUYI_WIP_PUSH=1
  git push` (the `run-gates` skill), never `--no-verify`. Its post-commit hook
  splits a merge commit that carries changes of its own into the merge
  and a commit of those changes (`cargo xtask mend-merges`, ticket 3532),
  so a merge of `main` never needs a force-push or a new PR. Its
  post-checkout hook, on Windows, compresses a new
  worktree's `target/` with NTFS (about half the disk, no slower), then
  seeds it from the main checkout's with that checkout's built
  `xtask.exe` and writes the outcome in `target/.shuyi-seed` (ticket
  3982); a full `cargo xtask gates` compresses a `target/` that lacks
  it, and seeds nothing. A passing
  run, full or `--fast`, then deletes the incremental caches of the
  other, idle worktrees (`cargo xtask trim-targets`, ADR-0121), never a
  worktree: `--fast` starts it in the background at most once a day, so
  a push never waits for it (ADR-0167).
- The command guard, `shuyi-guard` (`crates/guard`, ticket 3741), reads
  each shell command an agent runs, before it runs. It refuses a forced
  push, a bare `git stash pop`, `drop` or `clear` of the stash every
  worktree shares, a `git worktree remove` or `move` of a relative path
  (git may match another worktree's, ticket 3939), a rename of an open
  PR's branch, `--no-verify`, a change to `core.hooksPath`, and
  `git reset --hard` or `git clean -f`
  outside a scratch folder, and says the allowed form. Claude Code
  (`.claude/settings.json`), Codex (`.codex/config.toml`, once the
  project is trusted) and Cursor (`.cursor/hooks.json`) run it through
  `scripts/guard-hook.sh`, which refuses the command too when the guard
  can't build or run. Not covered: a bare MCP client or any harness
  without a pre-tool hook that can refuse a shell call, and a session
  with its hooks off (Claude Code's `disableAllHooks` or `--bare`,
  Codex's `[features] hooks = false` or an untrusted project). There
  only the pre-push hook's refusal of a forced update holds, and
  `--no-verify` skips even that: keep those rules by hand.
- Claude Code's hooks also run `cargo xtask pr-size --hook` before a
  commit, a push or `gh pr create` (a warning past the size reviews and
  mutation testing handle well, ticket 2053; on a commit, only the one
  that crosses 1,000 or 1,500 counted lines, ticket 3950), and `cargo
  xtask pr-title --hook` before
  `gh pr create` and `gh pr edit`, which refuses a `--title` CI's
  `tickets` job would fail (ticket 3918). Codex and Cursor have no
  per-command hook for them: run `cargo xtask pr-title "<title>"` before
  `gh pr create` (the `work-ticket` skill, §6).
- Never run mutation testing on Nick's machine (CI runs it).
- The pinned Rust (`rust-toolchain.toml`) moves with the `bump-rust` skill.
- The web build uses macroquad's own loader, not `wasm-bindgen`
  (game ADR-0034). A crate that needs `wasm-bindgen` doesn't work in the
  web build without a JS plugin of our own.
- Git remote: `https://github.com/ibasho-corp/shuyi-engine` (public).
