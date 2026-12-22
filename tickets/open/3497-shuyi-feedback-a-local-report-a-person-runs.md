---
id: "3497"
title: "shuyi feedback: a person, never an agent, writes a local bug report from the session's own problem codes and log, and nothing is ever sent"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: sign-off
completed:
---

# 3497 — shuyi feedback: a local report a person runs

## Context

The analysis of other engines (2026-11-28) found that the richest lessons
about where agents go wrong come from strangers' sessions, while Shuyi
learns only from its own eval runs (2524, 2525) and benchmarks (3432).
ForgeAX's "evolve" skill mines its own agents' transcripts; 3489 does the
same for our runs.

Nick ruled out every way of collecting data from users (`docs/decisions.md`,
2026-11-28, *no telemetry*):

> "I don't want any way of automatic data collection or telemetry sent
> without consent. T3code got in trouble for this recently. There should
> be no mechanism not even opt in to automatically hand us telemetry."

Asked whether a command that only writes a local file is still fine, he
said:

> "yes, local file, and the agent is expressly never allowed to run it.
> Only a human should be able to execute it."

So this command helps a **person** write a good bug report. It reads what
the session already left on disk, writes one Markdown file, and stops. The
person reads it and, if they choose, pastes it into an issue on this
repository by hand.

## Nick input

**Sign-off:** Nick runs `cargo shuyi feedback` once in a game made by
`shuyi new`, reads the file it writes, and says whether anything in it
should not be there.

## Scope

**In:**
- **`shuyi feedback`** (CLI only; `COMMANDS` in `crates/cli/src/lib.rs`).
  It writes `feedback-<date>-<time>.md` in the game's folder and prints
  the path. Nothing else.
- **What it reads**, all local and all the game's own:
  - the engine revision and the contract version (`contract::VERSION`);
  - `cargo shuyi doctor`'s answer (toolchain and libraries, no paths
    under the home folder: each is shown relative to the game or as
    `~`);
  - the problem codes (`SHnnnn`) in the last session's JSON log (3040)
    and the last `check` answer, each with its count and first message;
  - the last crash report's summary if one exists (3046), without its
    record;
  - a blank *What I was doing* and *What I expected* section for the
    person to fill in.
- **What it never does:** open a network connection, open a browser,
  call `gh`, read anything outside the game's folder and the engine's
  own cache, or include the game's source, files, saves or records. A
  test proves no socket is opened (the command runs under a harness that
  fails on any `std::net` use, through a feature-gated shim) and that
  every path in the file is relative or `~`.
- **A person runs it, never an agent.** It refuses, with `SH0001`-style
  text and exit code 2, unless all three hold:
  1. stdin and stdout are terminals (`std::io::IsTerminal`, as
     `contract/new/questions.rs` already uses);
  2. none of the agent markers is set in the environment: `CLAUDECODE`,
     `CLAUDE_CODE_ENTRYPOINT`, `CODEX_SANDBOX`, `CODEX_HOME` used by a
     running Codex, `CURSOR_AGENT`, `GEMINI_CLI`, `AIDER_*`, and the
     `SHUYI_AGENT` our own MCP host sets for the programs it starts. The
     list lives in one `const` with a comment saying how to add one;
  3. the person types back a word the command prints (four letters,
     picked from the clock's nanoseconds), so a pipe can't answer it.
- **No MCP tool.** `feedback` is not an `Op` and is not listed by
  `tools/list`; a test asserts it is absent from every MCP listing and
  from the `schema` output.
- **The rule written for agents.** The template's `AGENTS.md` and the
  `shuyi-debug-replay` skill say: "Never run `shuyi feedback`. If the
  person wants to report a problem, tell them the command and let them
  run it." `check-skills` keeps the line.
- `docs/contract.md` lists the command as CLI-only and people-only.

**Out (do not do):**
- Any sending, upload, opt-in or opt-out switch, endpoint or form.
- Filling in the issue on GitHub, or opening its page.
- Running it in CI.

## Implementation steps

1. Add `feedback` to `COMMANDS` and its module `crates/cli/src/feedback.rs`
   with the three guards first, then the readers, then the writer.
2. Set `SHUYI_AGENT=1` in the environment of every process the MCP host
   starts (`crates/cli/src/mcp/host.rs`), so a session can't run it
   through `run` either.
3. Add the agent rule to `templates/shuyi-default/base/AGENTS.md` and
   `skills/shuyi-debug-replay/SKILL.md`, then run the skill sync.
4. Document it in `docs/contract.md` and the book's *When something goes
   wrong* page.

## Acceptance criteria

- [ ] With stdin not a terminal, or with any listed marker set, the
      command exits 2 and writes nothing (one test per guard).
- [ ] A wrong typed word exits 2 and writes nothing.
- [ ] On a game with a log holding `SH0042` twice, the file lists
      `SH0042 ×2` with its first message, and holds no absolute path.
- [ ] No socket is opened (the shim's test), and `feedback` appears in no
      MCP listing or schema.
- [ ] The template's `AGENTS.md` and the skill carry the rule.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each guard; the path scrubber (a home path, a Windows path, a
  path inside the game).
- Integration: the file written for a fixture game's log, as a snapshot.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
