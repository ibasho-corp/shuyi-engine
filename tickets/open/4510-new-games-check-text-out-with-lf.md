---
id: "4510"
title: "A new game and its private repository check text out with LF, so a Windows build has the same content stamp as the others"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["templates/shuyi-default/base/**", "crates/cli/src/repos.rs", "crates/cli/src/repos/gitattributes.txt"]
---

# 4510 — A new game checks text out with LF

## Context

Found by the audit of 2026-12-22, twice, by reading the code.

A game made by `shuyi new` has no `.gitattributes`: the only dotfiles at
the root of `templates/shuyi-default/base` are `.gitignore` and folders.
With `core.autocrlf=true`, Git for Windows' default, git then checks its
text files out with CRLF. Ticket 3402's completion notes saw it happen in
a game's worktree and judged it harmless for the one hook they were about.
It isn't harmless for the game's files:

- `shuyi::files!` embeds each file's raw bytes, and `Bundle::fingerprint`
  (`crates/assets/src/bundle/fingerprint.rs:27`) hashes them. Its doc
  promises "the same on every platform". CRLF gives another hash.
- That hash is the `content` of `Made`, which stamps records and network
  hellos. A different one is refused: `shuyi replay` stops unless
  `--any-stamp` is given (`crates/cli/src/contract/replay.rs:600`), a
  session record won't play, and a server answers `Refusal::OtherBuild`
  (`crates/net/src/director.rs:514`).
- The game's own `export.yml` builds the Windows package on
  `windows-latest` from a plain checkout, and the web and Linux ones on
  Ubuntu. If the runner's git has `autocrlf` on (its usual default, not
  measured here), the packages of one tag carry two stamps.
- `.devcontainer/devcontainer.json` runs `bash scripts/setup-linux.sh`.
  Ticket 3591 found that bash stops on a CRLF copy at its first `then`,
  and fixed only `shuyi setup`.

What is certain: a clone or a worktree on a machine with `autocrlf=true`
refuses a record made in the folder `shuyi new` wrote, which has LF. An
agent in a worktree reads that as a desync. What depends on the runner:
the packages of a release, which matters to a game with online play.

The private repository `shuyi repos` makes has the same hole:
`crates/cli/src/repos/gitattributes.txt` says "Text files are kept with LF
line endings" over the line `* text=auto`, which still checks out CRLF.

**The last times:** 2279, 2297, 3575 and 3591 each fixed one reader or
writer of CRLF. The checkout itself was never fixed for games. The
engine's own `.gitattributes` has `* text=auto eol=lf`.

## Nick input

None.

## Scope

**In:**
- `templates/shuyi-default/base/.gitattributes`: `* text=auto eol=lf`,
  then a `binary` line for each binary type of
  `crates/cli/src/repos/gitattributes.txt` and of the engine's own
  `.gitattributes`, and for `*.pack`.
- **One list.** `repos.rs` takes the private repository's file from the
  template's (`template::built_in_base_file(".gitattributes")`, as
  `doctor/linux.rs` does for its script), and `repos/gitattributes.txt`
  goes.
- `site/tutorial/01-new` gets the same file, and the later steps are made
  again (`cargo xtask tutorial-steps --write`).
- For a game made before: two lines in the `shuyi-worktrees` skill, which
  say to add the file and run `git add --renormalize .` once.
- **Either order with 3491:** if 3491 is done, the template has a
  `.gitattributes` with its merge drivers: add these lines above them; if
  not, 3491 adds its two lines to this file.

**Out (do not do):**
- Changing line ends inside `Bundle::fingerprint`: it can't tell text from
  binary, and every stamp would move.
- A check in `release.yml` that every target has one stamp: a game may
  have files of one target only (`Bundle::for_target`), so stamps may
  differ on purpose.
- A `doctor` row that looks for CRLF in an older game.

## Implementation steps

1. Write the failing test first (below), and see it fail.
2. Add the file, and read it in `repos.rs`. `repos/tests.rs:1136`, `:1223`
   and `:1252` and `new/questions/tests.rs:468` name the file.
3. Run `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template` for
   `plans.golden`, and the tutorial's steps.
4. In the PR's own CI run of the `export` jobs, read `git config
   core.autocrlf` on the Windows runner once, and write the answer in the
   completion notes.

## Acceptance criteria

- [ ] A game made with `shuyi new`, committed, and cloned with `git -c
      core.autocrlf=true clone` has no `\r` in any text file, and the
      fingerprint of its `crates/game/files` equals the original's.
- [ ] The private repository's `.gitattributes` holds `eol=lf` and is the
      template's, byte for byte.
- [ ] A PNG and a WAV in that clone have the bytes they were committed
      with.
- [ ] The completion notes have a `Behaviour:` line, and a `Guard:` line
      naming the clone test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration (`crates/cli/tests/it/`), the guard: compose the template,
  `git init`, commit, clone with `core.autocrlf=true`, and compare two
  `Bundle`s of the `files/` folders. It needs no build, and fails today on
  any system, since `autocrlf=true` converts on checkout everywhere.
- Unit: the private repository's file is the template's.

## Completion notes

*(Filled in by the session that completes the ticket.)*
