---
id: "4535"
title: "shuyi mcp install never replaces a file it couldn't read, keeps every backup, and changes only its own lines"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/install.rs"]
---

# 4535 — `mcp install` keeps the user's file

## Context

Found by the audit of 2026-12-22, by reading the code.

`shuyi mcp install` writes the server's entry into each agent's project
file (`.mcp.json`, `.cursor/mcp.json`, `.vscode/mcp.json`,
`.gemini/settings.json`) and a time limit into `.claude/settings.json`. It
is one of the first commands a new user runs, on files that are theirs.
Four things in `crates/cli/src/mcp/install.rs`:

1. **A file it can't read is replaced, with no copy.** `plan` reads with
   `fs::read_to_string(&path).ok()` (lines 252 and 262), so any error looks
   like no file. `install` then writes a file with only shuyi's entry, and
   makes the backup only `if p.old.is_some()` (line 407). A file saved as
   UTF-16, which `>` writes in Windows PowerShell 5.1, is such an error. It
   can still be written, so the user's other servers or settings are gone.
   The question shows only `+` lines, as for a new file; with `--yes`
   nothing is asked. This is rare, but silent.
2. **The first backup is lost.** The copy is always `<file>.bak`, so a
   second install, with another `--command` or `--tools`, writes our own
   first version over the user's original (lines 408-411).
3. **Every key is sorted.** The file is parsed and printed again, and
   `serde_json` is built without `preserve_order`, so a user's
   `settings.json` comes back in another order at every level, with its
   own spacing gone. The diff they are asked to approve is mostly that
   noise. This happens on every install into a file that exists.
4. **A UTF-8 file with a byte order mark** is refused as "not JSON".

The existing test says a file it can't read stops it before anything is
written, but tries broken JSON only. No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- Reading: no file is no file; any other error stops the install with the
  file and why, before anything is written, as broken JSON does. A byte
  order mark at the start is accepted, and kept when the file is written.
- Backups: the next free name of `.bak`, `.bak2`, `.bak3`, made so that an
  existing one is never written over, and named in the output.
- The change is made in the text: the `shuyi` member of the servers, or
  `env.MCP_TIMEOUT`, is replaced or added at its place, with the file's own
  indentation and line ends. Everything else stays byte for byte. A file
  that isn't there is written as today.
- `file_text` and `settings_text` share their reading and checks, one
  function instead of two copies.

**Out (do not do):**
- `serde_json`'s `preserve_order`: a feature is on for the whole build, and
  the contract's schemas and golden files are printed with sorted keys.
- JSON with comments: still refused, as today.
- Codex's file, which is TOML (3786 does it, through the same `plan`, so
  its read follows the rule here).

**Estimated size:** about 330 lines (code 150, tests 170, docs 10).

**Split:** if the edit in the text passes 200 lines of code, land the
reading and the backups, and write a ticket for the edit.

## Implementation steps

1. The tests of 1 and 2, seen to fail.
2. `plan`: match the error's kind. The byte order mark.
3. The backup's name, with `OpenOptions::create_new`.
4. The edit: a small scanner over a text already known to be a JSON object
   finds a member's place by its key, at one level and then the next. It
   has three cases: the member is there, its parent is there, neither is.
   After the edit, parse the new text and compare it with the tree
   `file_text` makes today: if they differ, stop with an error.
5. Keep `Agent::file_text` and `settings_text` as the public functions
   they are.

## Acceptance criteria

- [ ] **Guard:** for each agent's file and the settings file, saved as
      UTF-16, `install` with `--yes` fails, names the file, and leaves every
      file as it was, byte for byte.
- [ ] Two installs with different `--tools` leave the user's original in
      `.bak` and the first install's version in `.bak2`.
- [ ] A settings file with keys in its own order, four-space indentation
      and CRLF line ends differs after the install only in the shuyi lines.
- [ ] A file with a byte order mark is accepted.
- [ ] A property test over generated JSON objects: the edited text parses
      to what the tree edit gives, and installing twice changes nothing
      the second time.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the edit's three cases, in an empty object, a one-line object and
  one with `shuyi` inside another key's value.
- Unit: the cases above, in `crates/cli/src/mcp/install/tests.rs`.
- Property: as above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
