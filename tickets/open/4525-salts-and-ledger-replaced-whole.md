---
id: "4525"
title: "shuyi reveal commit prints no digest whose salt it didn't keep, and the salts file and the recipients' ledger are replaced whole"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/reveal.rs", "crates/cli/src/reveal/commitment.rs", "crates/cli/src/export/recipient.rs", "crates/cli/src/export/recipient/ledger.rs", "crates/cli/src/contract/patch.rs"]
---

# 4525 — The salts file and the recipients' ledger are never half written

## Context

Two files of `shuyi-cli` are evidence that can't be made again: the
salts file of `shuyi reveal commit` (ADR-0116) and `recipients.ron`, the
signed ledger of `export --recipient` (ADR-0118). Three faults, read from
the code on 2026-12-22 and not run:

1. **A digest is printed whose salt is lost.** `run_commit`
   (`crates/cli/src/reveal.rs`:383) prints "committed to <file>:
   <digest>" for each file inside its loop, and saves the salts only after
   the loop. `shuyi reveal commit boss.md typo.md` prints `boss.md`'s
   digest, can't read `typo.md`, and ends with nothing saved. The salt was
   32 random bytes in memory, so that digest can never be opened, and the
   developer may publish it. A label already committed, or a salts file
   that can't be written, does the same.
2. **The salts file is written over in place.** `Salts::save`
   (`reveal/commitment.rs`:243) is a plain `fs::write`, which truncates
   first. A full disk or a kill in that short window loses the salt of
   every earlier commitment. It is rare. The command's own text says
   "without it no commitment opens".
3. **A failed signature spoils the ledger.** `ledger::save`
   (`export/recipient/ledger.rs`:270) writes the new `recipients.ron`,
   then calls `sign_file`, which first deletes `<file>.sig` (:191). For
   this file that is the ledger's own good signature. If `ssh-keygen` then
   fails, the ledger holds an unsigned entry for a copy that `overlay`
   deletes (`export/recipient.rs`:427-462), and every later `--recipient`
   is refused with "it was changed after it was signed" (:416), which is
   not what happened. It is rare: `draw_code` signs with the same key just
   before, so it takes an SSH agent that goes away in between, a security
   key that times out, a full disk or a kill. Signing the file by hand
   with `ssh-keygen -Y sign` repairs it, but nothing says so.

`shuyi patch` already replaces a file well: `temporary`, `write_through`
and `write` in `contract/patch.rs` (:672-728) write a new file beside it,
sync it and rename it.

**Last fixed:** no earlier ticket fixed this class. 2816 wrote the
commitments and 3302 the ledger.

## Nick input

None.

## Scope

**In:**
- A private module `crates/cli/src/replace.rs` with
  `replace(path, bytes) -> io::Result<()>`, made of `patch.rs`'s
  `temporary` and `write_through`, moved there. `patch` uses the same two
  and keeps its own hash check between the write and the rename.
- `Salts::save`, both files of `ledger::save`, and `contract/add.rs`:158
  (the game's `Cargo.toml`) use it.
- `run_commit` makes every commitment, saves, and only then prints: all of
  the files or none.
- `ledger::save` signs before it touches either file.
- A ledger with no signature gets a message of its own.
- **Either order with 3395** (one rename that waits out a short Windows
  hold): if 3395 is done, the rename in `replace` and the one `patch` keeps
  are its `held::replace`; if not, nothing to do (3395 changes them).
- **Either order with 3866** (the voice record and manifest written whole):
  if 3866 is done, its writes use `replace`; if not, nothing to do (3866
  uses it).

**Out (do not do):**
- Every other `fs::write` of the crate: what they write is made again by
  the same command. The pin files (`private_assets.rs`:329,
  `repos.rs`:1676) hold one commit id.
- A retry of a refused rename (3395 does it), or `shuyi-app`'s saves
  (4331 does them).
- A command that signs the ledger again.

## Implementation steps

1. Move `temporary` and `write_through` to `replace.rs`. Three things
   change there:
   - `write_through` copies the old file's permissions only when there is
     an old file. A new salts file has none.
   - `replace` opens an existing file for writing first, as `patch`'s
     `write` does, so a read-only file is still refused.
   - `replace` resolves a path that is a link, so the link stays and its
     target is replaced.
   The temporary file is removed on any error. Its name starts with a dot
   and the file's own name, so a maker who finds one after a kill can tell
   that a salts file's leftover is private.
2. `run_commit`: collect `(file, sha256)`, call `kept.save(&path)?`, then
   print the lines in the order they have today.
3. `ledger.rs`: a function `signed(key, namespace, bytes)` that writes the
   bytes to a file in `scratch(..)`, signs it there and removes the
   folder. `draw_code` and `save` both use it, so `sign_file` only ever
   deletes a `.sig` in a scratch folder, and the file's count in
   `contract/paths.rs`'s `REMOVES_FOLDERS` stays 2. `ssh-keygen -Y sign`
   signs the bytes and the namespace, not the name.
4. `save`: sign the new text, `replace` the ledger, `replace` the
   signature. Two files can't be replaced in one step, so a kill between
   the two renames still leaves a pair that doesn't verify. The message
   covers it (step 5).
5. `overlay`: for `ledger::check(..) == None`, say that the ledger has no
   signature and give the command that signs it
   (`ssh-keygen -Y sign -n shuyi-recipients -f <key> <ledger>`), for a
   developer who trusts what it holds. For `Some(false)`, keep today's
   words and add "or a run stopped while it wrote it". Never sign it for
   them.

## Acceptance criteria

- [ ] `reveal commit good.md missing.md` exits with an error, prints no
      digest and leaves the salts file byte for byte as it was (or not
      there, on a first run).
- [ ] The same holds when the salts file is read-only.
- [ ] `ledger::save` with a key file that isn't a key fails, leaves both
      files byte-equal, and `ledger::check` still answers `Some(true)`. On
      a first ledger it leaves neither file.
- [ ] A ledger without its `.sig` is refused with the signing command, not
      with "changed after it was signed".
- [ ] `patch`'s tests pass unchanged.
- [ ] Guard (AGENTS.md rule 14): a test reads `reveal/commitment.rs` and
      `export/recipient/ledger.rs` and fails on an `fs::write` outside
      their tests, but for the ones into `ledger.rs`'s scratch folder,
      which it counts with why, as `REMOVES_FOLDERS` does.
- [ ] The completion notes have a `Guard:` line and a `Behaviour:` line
      (`shuyi-cli`: `reveal commit` prints after it saves, and the
      ledger's new message).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, `replace.rs`: a new file, an old one, a read-only one, a link, and
  a write that fails (a folder at the path): the old bytes stay and no
  temporary file is left.
- Unit: `run_commit` with a good and a bad file; `ledger::save` with a bad
  key, with and without an earlier ledger.

## Completion notes

*(Filled in by the session that completes the ticket.)*
