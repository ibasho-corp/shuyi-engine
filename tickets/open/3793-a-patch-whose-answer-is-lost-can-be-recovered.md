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

The answer (`base`, `hash`, `inverse`) is known before the rename. So
`patch` can save it first, and the same call sent again, which a stale
`base` refuses today, can answer it.

Amended 2026-12-22 (audit): one shape in place of two. The other, a code of
the MCP server's own, couldn't keep the `inverse`.

## Nick input

None.

## Scope

**In:**
- **Saved before the rename.** `write` (`patch.rs:674`) saves the answer
  between its second check of the file's hash and the rename: one file for
  each patched file, under the project's `target/shuyi/patch/`, written to
  a temporary file and renamed. Not earlier: a writer about to be refused
  as stale would replace the answer of the patch that landed. It holds
  `base`, `hash`, the rest of the answer, and a hash of the call's `ops`
  and `print`, which shapes the answer.
- **Answered on a retry.** When a call's `base` is stale (`read`,
  `patch.rs:483`), `patch` reads the saved answer. If its `base` and its
  call's hash are this call's, and its `hash` is the file's hash now, it is
  the answer: `written: true`, the same `inverse`, and a line in `limits`
  saying an earlier call applied it. Otherwise `SH3021`, as today. A dry
  run never reads it.
- A saved answer that can't be written adds a line to `limits` and never
  fails the patch.
- `docs/contract.md`'s `patch` and `SH3021`'s page say it: after a lost
  answer, send the same call again. With no `base`, a call sent twice
  can't be told from two equal calls, so a call that may be repeated
  carries its `base`.
- No new input field, problem code or path in the MCP server.
- **Either order with 4546:** if 4546 is done, the answer kept for a lost
  patch covers a set of files, its `inverse_files` too; if not, nothing to
  do (4546 widens it to a set).

**Out (do not do):**
- Locks between writers (3773 documents the window).
- More than the last answer of each file.

## Implementation steps

1. The saved answer in `contract/patch.rs`: written in `write`, read where
   `read` finds a stale `base`.
2. The tests, the one through the MCP server with a host that stops after
   the write and before its reply.
3. `docs/contract.md` and `crates/cli/errors/SH3021.md`.

## Acceptance criteria

- [ ] A patch with a `base` whose host stops after the write and before its
      reply: the same call again answers `written: true`, and its `inverse`
      undoes the edit.
- [ ] Stopped before the rename, the same call again applies the patch as a
      first call does.
- [ ] After another writer changed the file, or with other ops, the call is
      refused as `SH3021`, and nothing of the saved answer is given.
- [ ] A writer refused as stale leaves the saved answer of the patch that
      landed.
- [ ] A `target/` that can't be written doesn't fail a patch.
- [ ] `docs/contract.md` says what a client does after a lost answer, with
      a `base` and without.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each acceptance case above over `patch`.
- Integration: the host that stops after the write, through the MCP
  server.

## Completion notes

*(Filled in by the session that completes the ticket.)*
