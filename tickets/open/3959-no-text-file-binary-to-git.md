---
id: "3959"
title: No tracked file is binary to git unless `.gitattributes` says so
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3959 — No tracked file is binary to git unless `.gitattributes` says so

## Context

Git calls a file binary when it holds a NUL byte, a lone carriage return
or too many other control bytes. `git diff` then prints `Binary files
differ`, `git diff --numstat` prints `-` for its lines, and GitHub's PR
view, CodeRabbit (ADR-0174) and `typos` skip it. Review never sees that
file's text.

`crates/xtask/src/locks.rs` (210 lines, ticket 3921, PR #869) holds one
raw NUL byte: the char literal of `.split('…')` at line 28, typed as the
byte itself instead of `'\0'`. In #869 GitHub listed it with 0 additions
and 0 deletions (`gh pr view 869 --json files`), so nobody reviewed any
of its 210 lines. `grep` treats it as binary too (`Binary file
crates/xtask/src/locks.rs matches`).

Git's own content check is what `git ls-files --eol` prints as `i/-text`
(the index) and `w/-text` (the working tree). It reads the whole file,
whereas `diff` reads only the first 8,000 bytes. On `main` at `18d91cf`,
`git ls-files --eol | grep 'i/-text' | grep -v 'attr/-text'` lists ten
files that `.gitattributes` (`* text=auto eol=lf`) treats as text:

| File | Why git reads it as binary | Where it came from |
| ---- | -------------------------- | ------------------ |
| `crates/xtask/src/locks.rs` | a raw NUL at line 28 | 3921 (#869) |
| `tickets/done/3307-…-on-the-web.md` | a raw NUL at line 113, in a pasted log line: the old web bundle's name for a dropped file ended in a NUL, and the notes quote it as logged | 3307 (#354) |
| `tickets/done/3048-…-appinfo-at-run-time.md` | a raw carriage return at line 465 (``- `--check` ignores `^M` ``) | 3048 |
| `crates/app/src/audio/native_music.rs` | raw bytes 0x01, 0x00, 0x02 and 0x04 in the byte strings at lines 343 and 346 (`ogg_framing`). This one is past 8,000 bytes, so `diff` still shows it, but it is the same mistake | 2234 (#537) |
| `crates/{assets,net}/tests/fuzz-regressions/…` (4 files: `pack/header-only`, `deep-nesting`, `hello`, `turn-out-of-turn`) | really binary: fuzz inputs (ADR-0172), with no `binary` line | 3552, 1140 |
| `.sentry-native/settings.dat`, `examples/hello-grid/.sentry-native/settings.dat` | binary data that the Playdate Simulator's crash reporter (sentry-native 0.14.2) writes in the folder it runs from. Both `.sentry-native/` folders (16 tracked files: an install id, a session and a crash event each) were committed by mistake with 3010 (`90ea5aa7b`). Ticket 3077 removes them and ignores the folder | 3010 |

No ticket fixed this before: searching `tickets/done` and `git log` for
"NUL byte", "as binary" and "binary file" finds only unrelated hits.
There is no guard. Every time, the raw byte came from a paste or an
editor and nothing noticed. That makes this a class problem (`AGENTS.md`
rule 14): the fix is a check over every tracked file, not over one file.

## Nick input

None.

## Scope

**In:**
- `cargo xtask check-text-files`: fails each tracked file that git reads
  as binary (`i/-text` or `w/-text` in `git ls-files --eol`) while
  `.gitattributes` doesn't mark it binary (its `attr/` field has no
  `-text`). Each failure names the path, the first line holding the
  byte, and the byte (`0x00`, `0x0d`). It also says how to fix it:
  write the byte as an escape (`'\0'`, `b"\x01"`, `\r`) or, for a file
  that really is binary, give it a `binary` line in `.gitattributes`.
- A fast gate, which runs in CI too.
- The ten files fixed, the Simulator's two by a `binary` line:
  - `locks.rs`: `'\0'`.
  - `native_music.rs`: `b"\x01vorbis\0\0\0\0\x02"` and `b"OggS\0\x04"`.
    The bytes stay the same, and its tests prove it.
  - 3307's notes: the quoted name ends in `\0`, as Rust's `Debug` would
    print it.
  - 3048's notes: `` `\r` `` in place of the raw carriage return.
  - `.gitattributes`: the four binary fuzz inputs are `binary`. Their
    `README.md` stays text, and so does
    `crates/script/tests/fuzz-regressions/deep-expression`, a text
    input (`i/lf` today) that keeps its diff:
    ```text
    crates/assets/tests/fuzz-regressions/pack/* binary
    crates/net/tests/fuzz-regressions/* binary
    crates/net/tests/fuzz-regressions/README.md text eol=lf diff merge
    ```
  - `.gitattributes`: `**/.sentry-native/settings.dat binary`.
    **Either order with 3077:** if 3077 is done, the files are gone: leave
    this line out. If not, add it, and 3077 removes it with the files.
    The README line comes after the glob, so its `text diff merge`
    wins. Check with `git ls-files --eol` that the four are
    `attr/-text` and the READMEs and `deep-expression` aren't.
- `docs/formats.md`'s *Fuzzing* says a kept regression input that is
  binary gets a `binary` line in `.gitattributes`, and that the check
  fails it otherwise.

**Either order with 3922:** if 3922 is done, it adds tests to
`locks.rs` and may have fixed its NUL first: fix only what is left; if
not, nothing to do (3922 fixes the NUL, as this ticket's Scope says, if
it lands first).

**Out (do not do):**
- Changing the check of `git diff` or CodeRabbit's settings: once no
  text file is binary, they see everything.
- A rule on valid UTF-8 or on other characters (zero-width, bidi
  controls): not what makes git hide a file. File a ticket if wanted.
- Other `.gitattributes` lines for binary types already listed there.
- Removing the `.sentry-native/` folders and their `.gitignore` line:
  3077. `crates/cli/build.rs` and
  `crates/xtask/tests/fixtures/conflict-pairs.ron` only name the
  folder; neither reads it.

## Implementation steps

1. `crates/xtask/src/text_files.rs`, modelled on `paths.rs`
   (`check-paths`): run `git ls-files --eol -z` at the root. Each
   NUL-separated entry is `i/<info> w/<info> attr/<attrs> \t<path>`:
   split at the first tab, and read the path as lossy UTF-8. Keep the
   entries whose `i/` or `w/` info is `-text` and whose `attr/` field
   doesn't contain `-text`. Git decides what is binary, and the check
   doesn't second-guess it: a CRLF file is `i/crlf`, not `-text`, and
   passes. For each kept entry, read the bytes (the working tree's when
   `w/` is `-text`, else `git show :<path>`; a path missing from the
   working tree with a clean index is skipped). Find the first byte that
   is NUL, a CR not followed by LF, or another control byte below 0x20
   other than tab, LF, CR and form feed, and name its line. If none is
   found (git flagged it for too many bytes of 0x7f–0x9f, say), name the
   file alone. Keep the parsing and the byte finder as pure functions,
   so the tests need no git.
2. Wire `check-text-files` into `crates/xtask/src/main.rs` beside
   `check-paths`, and into `crates/xtask/src/usage.txt`.
3. `crates/xtask/src/gates.rs`: `gate("text files", "tickets",
   Filter::Always).fast(Fast::Yes)` with a `hint` (escape the byte or
   mark the file binary) and the step `cargo xtask check-text-files`.
   Add the matching step to `ci.yml`'s `tickets` job, after *Check
   nothing the engine ships needs the siblings*, with a comment naming
   this ticket. `cargo xtask ci-jobs --check` and the gates' tests say
   whether anything else must list it.
4. Fix the files as the Scope says, and write `docs/formats.md`'s
   line. Run `cargo test -p xtask locks`
   (it matches `update_locks` too) and `cargo test -p shuyi-app
   native_music` (`ogg_framing` is in its `mod tests`).
   Both must pass unchanged.
5. Docs (the `document` skill): the `run-gates` skill's lists of what
   `--fast` runs (its `description:` and the command's comment under
   *Before a push*). `AGENTS.md` names only some of them, so it needs
   no change. Run `pwsh -File
   scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] `git ls-files --eol | grep -E '[iw]/-text' | grep -v 'attr/-text'` prints nothing.
- [ ] `git diff --numstat $(git hash-object -t tree /dev/null) HEAD` prints `-` only for files `.gitattributes` marks binary.
- [ ] `cargo xtask check-text-files` passes on the branch, and fails on a scratch copy with a raw NUL put back into `locks.rs`, naming `crates/xtask/src/locks.rs`, line 28 and `0x00`.
- [ ] `cargo xtask gates --fast` runs it, and CI's `tickets` job does too.
- [ ] `git ls-files --eol` shows `attr/-text` for the four binary fuzz inputs, and an `attr/text` field (no `-text`) for the fuzz READMEs and `deep-expression`, whose diffs still show as text.
- [ ] `native_music.rs`'s and `locks.rs`'s tests pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`text_files.rs`): parsing `git ls-files --eol -z` output: a text
  file passes, an `i/-text` file with `attr/text=auto` fails, an
  `attr/-text` (binary) one passes, and a `w/-text` only one fails. The
  first-bad-byte finder handles a NUL, a lone CR, a CRLF (passes), a tab
  (passes) and 0x01, each with its line number.
- Integration: the checkout itself passes (as `paths.rs`'s test reads
  the repository).

## Completion notes
