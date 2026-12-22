---
id: "3793"
title: "A `patch` whose answer is lost after its write can be told apart and its undo recovered"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3773"]
nick_input: none
completed:
---

# 3793 — A lost `patch` answer can be recovered

## Context

Found by CodeRabbit's reviews of 3773 (PR #919), three times. `shuyi
patch` (`crates/cli/src/contract/patch.rs`) renames its new file over the
old one, and only then is its answer serialized and sent. Through MCP the
answer crosses one or two processes: the game's tool program
(`mcp-host`), and a forwarded workspace server when the engine moved
under the session. If either stops between the rename and the reply,
the client gets a game-program error (`SH3005`). It can't tell a patch
that never ran from one that wrote its file, and the answer's `inverse`
and `hash` are gone.

What holds today:

- A retry with the same `base` is refused as stale (`SH3021`) if the
  first write happened, so no edit applies twice, but the undo is lost.
- A retry with no `base` can apply an edit twice (an `add` at `/items/-`).
- 3773 keeps the MCP server from sending a patch again to a fresh server
  when the first answer said `written: true`.

## Nick input

None.

## Scope

**In:** one of these, chosen and written in the ticket before the code:
- the writer keeps its last answers (file, base, hash, inverse) beside
  the project, and `patch` with an `answer_for` (a base and the ops'
  hash) answers a patch it already applied; or
- the MCP server answers an unknown outcome as its own code, naming the
  file's hash now, so the client re-reads before it retries.

Each says in `docs/contract.md` what a client does after a lost answer.

**Out (do not do):**
- Locks between writers (3773 documents the window).

## Implementation steps

1. Choose the shape (the two above, or better), write it here.
2. Implement it in `contract/patch.rs` and the MCP server's error path
   (`crates/cli/src/mcp/server.rs`, `away_ended` and the host's reply).
3. Tests: a host that stops after the write and before its reply.

## Acceptance criteria

- [ ] A patch whose host stops after the write and before its reply
      can be told from one that didn't run, and its `inverse` is still
      at hand.
- [ ] A retry with no `base` after a lost answer doesn't apply the edit
      twice, or the docs say how a client avoids it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the host that stops after the write, through the MCP server.

## Completion notes

*(Filled in by the session that completes the ticket.)*
