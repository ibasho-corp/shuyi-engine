# ADR-0214: Shuyi Crew is part of developing the engine and never of what it ships, pinned by revision until it ships versions

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related tickets:** 3771 (this), 3772 (the engine pins Shuyi Crew),
  3775 (the pin becomes a version in `crates/xtask/Cargo.toml`),
  3776–3780 (the halves 3758 cut, restored)
- **Amends:** ADR-0210 §2 (the engine's development may run Shuyi Crew, and only what the engine ships never names or needs it); ADR-0210 §6 (a `crew#` id may be a blocker, read from Shuyi Crew's tickets as a `game#` id is from the game's); ADR-0210 §7 (the guard holds what the engine ships)
- **Governs:** `crates/xtask/src/siblings.rs`,
  `crates/xtask/src/tickets.rs`, `crates/xtask/src/tickets/moved.rs`,
  `crates/xtask/src/tickets/ready.rs`,
  `crates/xtask/src/tickets/release.rs`, `AGENTS.md`,
  `tickets/README.md`

## Context

ADR-0210 moved the orchestrator and the harness mod out of the engine as
Shuyi Crew and Shuyi Studio, under the rule of Nick's decision of
2026-12-03: the engine never waits on them. Its §2 kept every gate, CI
job, git hook, tracked harness hook and required skill step from running
them, §6 failed a `crew#` id in a `blocked_by`, and §7's guard,
`cargo xtask check-siblings`, held both.

On 2026-12-12 Nick decided otherwise for the engine's own development
([`decisions.md`](../decisions.md), *Shuyi Crew is required to develop
the engine and the game, and optional to use the engine*): "as far as
developing the engine - it is required, as far as using the engine -
optional". The engine pins Shuyi Crew as the game pins the engine
(3772). Five halves of the moved tickets were cut by 3758 only because
of the old rule (a pre-commit claim hook, a `reference-transaction`
hook, the conductor's form of hard rule 1, the journal's messages in the
`work-ticket` skill, and hooks in the tracked `.claude/settings.json`).

On the same day Nick set how the pin is held (decision of 2026-12-12,
*the engine pins Shuyi Crew by revision until it ships versions*): "the
pinned rev will turn to a classic version call out once shuyi crew is
shipping versions rather than commits. So pinned rev bandaid for now and
versions in cargo toml later". Shuyi Crew's crates, `shuyi-crew` and
`shuyi-crew-plan`, are held on crates.io by `0.0.0` placeholders, and
their first release is crew#0005.

What the decision keeps: nothing a game gets from the engine depends on
Shuyi Crew. A game's developer may take it as a pass-through.

## Decision

**1. Developing the engine requires Shuyi Crew.** The engine's gates, CI
jobs, git hooks (`scripts/git-hooks/`), tracked harness settings
(`.claude/settings.json`'s `hooks`, `.codex/config.toml`, `.mcp.json`)
and the skills that work its tickets (`.claude/skills/`) may run it, the
revision the engine pins (§3). A clone sets it up once (3772 writes
how), as it sets git's hooks.

**2. Using the engine never requires it.** What the engine ships never
names or needs Shuyi Crew or Shuyi Studio:

- its crates, every one of `crates/` but `crates/xtask` (the `shuyi`
  command and its MCP server included);
- `templates/`, which `shuyi new` writes into a game, hidden files
  included;
- the skill pack in `skills/`, but for a pass-through: a sentence that
  opens "If Shuyi Crew is installed," (or "If Shuyi Studio is
  installed,", or "If Shuyi Crew and Shuyi Studio are installed,") and
  says nothing of what to do without it. Offered, never needed: a game
  without Shuyi Crew works as before.

**3. The pin: a revision now, a version later.**

- *Now, a stopgap.* Shuyi Crew ships no version yet, so the engine pins
  one of its commits (`shuyi-crew.rev`, 3772) and runs the program
  `cargo xtask crew` installs from it. There is no Cargo edge: no
  `Cargo.toml` of the workspace names `shuyi-crew`, `shuyi-crew-plan` or
  `shuyi-work`, `crates/xtask/Cargo.toml` and the root's included, so
  Shuyi Crew's dependencies never enter the engine's `Cargo.lock` or
  `cargo deny`, and `deny.toml` keeps `allow-git = []`.
- *Once Shuyi Crew ships versions* on crates.io (crew#0005), the pin is a
  version requirement in `crates/xtask/Cargo.toml`, as any other
  dependency of the engine's tools: the lock file holds the release,
  `cargo deny` reads its dependencies and licenses, and a pin move is a
  PR that changes it. `shuyi-crew.rev` and its install go, and the guard
  lets `crates/xtask/Cargo.toml` alone name Shuyi Crew's packages. A
  shipped crate's manifest never does. 3775 does this.

**4. A `crew#` blocker.** An engine ticket's `blocked_by` may name a
Shuyi Crew ticket, `crew#NNNN`. It is done when Shuyi Crew's `main` has
it in `tickets/done/`, read with `gh api` as a `game#` id is read from
the game's (`--crew-repo <path>` reads a checkout instead), and the lint
warns, never fails, when it can't be read. `cargo xtask tickets ready`
waits on it as on a game ticket, and sets apart, with why, a ticket that
waits only on siblings' tickets that couldn't be read. The release's
list (`cargo xtask roadmap`) names it and never follows it, so a row
that waits on one is never marked ready. A moved id written bare still
fails, and names the form to write (`crew#3701`).

**5. The guard** (rule 14): `cargo xtask check-siblings` fails a mention
of Shuyi Crew or Shuyi Studio in `crates/` but `crates/xtask/`, and in
`templates/`; a sentence of `skills/` that names them without its own
opening, or a step that goes on to "otherwise", "else", "if not" or
"install"; a `Cargo.toml` of the workspace naming their packages (§3);
and a `crates/work` folder. The folders `shuyi` embeds whole (the
default template and the pack, `crates/cli/build.rs`) are read whole, as
the embedder reads them, build output and nested checkouts included. It
no longer reads `.github/`, `scripts/`,
`crates/xtask/src/gates.rs`, `.mcp.json`, `.codex/config.toml`,
`.claude/settings.json` or `.claude/skills/`. It stays a gate of
`cargo xtask gates --fast` and a step of CI's `tickets` job.

ADR-0210's §1 (placement), §3 (the seam, as ADR-0211 amends it), §4
(separate state) and §5 (what stays the engine's) stand.

## Consequences

- The engine's tickets that need Shuyi Crew can say so in `blocked_by`
  and be picked up in order, as tickets that need the game already are.
- The engine's process now waits on Shuyi Crew: a red `crew` job (3772)
  is the engine's to fix, by moving the pin or the profile. The pin lags
  Shuyi Crew's head on purpose, so a change there never breaks the
  engine until a pin PR takes it.
- A contributor needs Shuyi Crew installed to run the engine's full
  process. A game's developer never does.
- While the pin is a revision, Shuyi Crew's dependencies are outside
  `cargo deny`: the engine runs a program built from them but ships none
  of it. When the pin becomes a version (3775), they are audited as the
  engine's other tools' dependencies are.
- The guard reads words, so the shipped side can't mention Shuyi Crew
  even in passing, outside a pack skill's opening. That is the price of
  a check that can't read intent; a crate that needs to explain itself
  links the docs instead.
- `tickets ready` and the lint may call `gh` for Shuyi Crew's tickets as
  well as the game's, and only when a ticket names one.

## Alternatives considered

- **Keep the rule *the engine never waits on them*.** Nick's decision of
  2026-12-12 reverses it for the engine's development: he uses Shuyi
  Crew to develop the engine and the game.
- **A version in `Cargo.toml` now.** Shuyi Crew has published no version
  yet (its first is crew#0005), and a git dependency would need
  `deny.toml` to allow a git source. The revision pin is the stopgap
  until a version exists (Nick, 2026-12-12).
- **A Cargo git dependency at the pinned revision.** It would put Shuyi
  Crew's dependency tree in the engine's lock file and its audit before
  Shuyi Crew has settled one, and open `allow-git` for one crate. Running
  the pinned program gives the same pin with none of that, and the
  version requirement later gives the audit with a published release.
- **Guard the engine's whole tree, with exceptions for the development
  side.** The development side is the larger and the faster-moving one
  (workflows, hooks, skills): listing what may name Shuyi Crew would grow
  with every hook. The shipped side is a few folders that change rarely.
