# ADR-0210: Shuyi Crew and Shuyi Studio live outside the engine, which never waits on them

- **Status:** Accepted
- **Date:** 2026-12-11
- **Related tickets:** 3756 (this), 3757 (Shuyi Crew's repository), 3758
  (the studio's tickets move there)
- **Amends:** ADR-0187 (the studio is built in `ibasho-corp/shuyi-crew`, not in the engine's `crates/work`, `shuyi work`, `tools/layers.ron` or MCP contract)
- **Governs:** `AGENTS.md`, `tools/moved-tickets.ron`,
  `crates/xtask/src/siblings.rs`, `crates/xtask/src/tickets/moved.rs`,
  `tickets/README.md`

## Context

ADR-0187 designed the studio (the planner, live state and claims,
landing, `status`, context packs, the conductor and its loop, messages
between runs) and placed all of it in the engine: a crate `crates/work`
(`shuyi-work`) with its line in `tools/layers.ron`, a `shuyi work`
subcommand of `shuyi-cli`, `shuyi://status` in the engine's MCP, and the
journal's schema in `crates/cli/schemas/`.

On 2026-12-03 Nick decided that the orchestrator and the harness mod are
projects of their own, usable outside a game engine: **Shuyi Crew** (the
orchestrator) and **Shuyi Studio** (the mod), both in one new repository,
`ibasho-corp/shuyi-crew`, for now ([`decisions.md`](../decisions.md),
*the orchestrator and the studio's mod leave the engine, as Shuyi Crew
and Shuyi Studio*). He asked that the split be "very low friction with
our engine process", and the decision's rules say the engine never waits
on them.

None of ADR-0187's in-engine pieces is built (no `crates/work`, no
`shuyi-work` line in `tools/layers.ron`, checked 2026-12-03 and again on
2026-12-11), so the split moves no code: only the record, the ticket
lint, and a guard.

## Decision

**1. Placement.** Shuyi Crew and Shuyi Studio live in
`ibasho-corp/shuyi-crew`. The engine gets no `crates/work`, no
`shuyi-work`, `shuyi-crew` or `shuyi-crew-plan` package, no `shuyi work`
subcommand, no `tools/layers.ron` line for them, and nothing of their
journal or status in the engine's MCP contract, so no contract `VERSION`
bump (ADR-0150) ever follows one of their changes. ADR-0187's body stays
the design Shuyi Crew builds, apart from where it lives.

**2. The one rule.** Dependencies point from Shuyi Crew to the engine's
commands, never back:

- no engine gate, CI job, git hook, tracked harness hook
  (`.claude/settings.json`'s `hooks`, `.codex/config.toml`, `.mcp.json`)
  or required skill step runs Shuyi Crew or Shuyi Studio. A skill may name
  them only in a step that opens "If Shuyi Crew is installed," (or "If
  Shuyi Studio is installed,", or "If Shuyi Crew and Shuyi Studio are
  installed,") and says nothing of what to do without them. An
  `enabledPlugins` or `extraKnownMarketplaces` entry is allowed: enabling
  a plugin is each user's choice, and the mod fails open (3757);
- the engine has no Cargo edge to them (`deny.toml` keeps
  `allow-git = []`);
- no engine ticket has a `crew#` id in `blocked_by`.

**3. The seam.** Shuyi Crew reaches a project through the commands it
names in a config file at the project's root (3757 names the file and
its schema). For the engine those are today's `cargo xtask tickets
footprint|conflicts|doubt` and `cargo xtask next-id`. The engine owns
those commands and their JSON; Shuyi Crew adapts, and asks for a new
command or field with a ticket here, as the game does.

**4. Separate state.** Shuyi Crew keeps its refs under
`refs/shuyi-crew/*` and its files under `<git common dir>/shuyi-crew/`.
The engine keeps `refs/shuyi/*` (`next-id`, 3564; claims, 3572) and
`<git common dir>/shuyi/`.

**5. What stays the engine's** and keeps changing here: `next-id`, the
ticket lint, `tickets footprint`, `conflicts` and `doubt`,
`check-merges` and `mend-merges`, the ADR index bot, `shuyi-guard`
(3741), and the `work-ticket` skill's messages between sessions (3729),
which stay the protocol when Shuyi Crew isn't installed.

**6. Ticket ids.** A Shuyi Crew ticket is written `crew#NNNN` in this
repository, as a game ticket is `game#NNNN`. The tickets that move keep
their numbers; [`tools/moved-tickets.ron`](../../tools/moved-tickets.ron)
lists each one with its sibling (`"3701": "crew"`), or `"retired"` for
one deleted as replaced (3702), which has no form to write; 3758 fills
it.
The ticket lint (`crates/xtask/src/tickets/moved.rs`):

- fails a `crew#` id in an engine ticket's `blocked_by`;
- fails a moved id written bare in an open engine ticket's title, text
  or `blocked_by`, and names the form to write (`crew#3701`). One right
  after a `#` is not bare. Done tickets, ADRs, research and
  `docs/decisions.md` are history, and are not read;
- accepts `crew#NNNN` as where a criterion not done went.

`next-id` doesn't change: it never fills a gap, and the highest 37xx id
stays in the engine, so a moved number is never handed out again. The
lint never looks a `crew#` id up on GitHub, since no engine ticket may
wait on one.

**7. The guard** (rule 14): `cargo xtask check-siblings`
(`crates/xtask/src/siblings.rs`) fails a mention of them in
`.github/workflows/`, `.github/actions/`, `scripts/` (git's hooks and
the scripts the workflows run), `crates/xtask/src/gates.rs`,
`.mcp.json`, `.codex/config.toml` or `.claude/settings.json`'s `hooks`;
a skill's sentence (in `.claude/skills/` or `skills/`) that names them
without its own opening, even after an optional one in the same step,
or a step that goes on to "otherwise", "else", "if not" or "install"; and a `crates/work` folder or a `Cargo.toml` naming
`shuyi-work`, `shuyi-crew` or `shuyi-crew-plan`. It is a gate of `cargo
xtask gates --fast`, so the pre-push hook runs it, and a step of CI's
`tickets` job. It also keeps anyone from starting ADR-0187's in-engine
plan by mistake before 3758 moves its tickets out.

## Consequences

- The engine's process never slows for Shuyi Crew: no gate, job or hook
  of it changes when Shuyi Crew does, and Shuyi Crew's own CI checks
  itself against the engine's `main` (3757).
- Shuyi Crew can serve any repository, as Nick asked, since it knows the
  engine only through commands the engine owns.
- A change Shuyi Crew needs from the engine is a ticket here, worked as
  any other; Shuyi Crew can't make the engine wait for it.
- Two ticket lints now read moved ids: the engine's fails a bare one, and
  Shuyi Crew's reads `engine#` ids (3757).
- The guard reads words, so a skill that wants to mention Shuyi Crew in
  passing (not as a step) must still open with the condition. That is
  the price of a check that can't read intent.
- AGENTS.md's rule 12 (no PRs or issues on other projects) is about
  other people's projects; Shuyi Crew is ours, and a request from it
  becomes a ticket here.

## Alternatives considered

- **Keep the studio in the engine, as ADR-0187 placed it.** Nick's
  decision of 2026-12-03 moved it out: the orchestrator is useful outside
  a game engine, and its churn would run through the engine's gates and
  contract version.
- **A Cargo dependency on Shuyi Crew's planner** (to reuse its graph in
  `tickets ready`). It would make the engine's build wait on Shuyi
  Crew's releases, and put a git dependency past `deny.toml`. The engine
  keeps its own small ticket tools instead.
- **A guard that only reads Cargo manifests.** The likelier way back in
  is a hook or a required skill step, not a crate: the words in hooks,
  workflows and skills are where the engine would start waiting.
- **No guard, only the rule in `AGENTS.md`.** Rule 14: a sentence in a
  document is not a guard.
