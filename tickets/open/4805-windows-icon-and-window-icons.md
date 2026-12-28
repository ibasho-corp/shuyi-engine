---
id: "4805"
title: "A changed icon, name or publisher always reaches the exported Windows program, and an unchanged icon is never called out of date"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/export/desktop.rs", "crates/cli/src/app_info.rs", "tools/export-check/identity.sh"]
---

# 4805 — A game's identity is judged by what it holds

## Context

Found by the audit of 2026-12-22. Two checks of a game's identity files
look at the wrong thing.

**The Windows program can keep an old icon.** `windows_resource`
(`crates/cli/src/export/desktop.rs:570-593`) compiles the icon, name,
publisher and version into
`<target folder>/shuyi-export/<bin>-<version>-windows/app.o`, and
`ExportCx::rustc_args` (`crates/cli/src/export.rs:696-702`) hands that
path to the linker as `-C link-arg=<path>`. Cargo compares a build's
arguments as text. It doesn't read the file one names, and nothing
prints a `rerun-if-changed` for it. So when only the object's contents
change, the arguments are the same, cargo calls the program fresh, and
the package ships the old resource with an ok answer.

Who it reaches:

- a game with an `app` part and no `app.code`: a changed `name`, `build`,
  `publisher` or `icon`, with the version unchanged. The engine's fixture
  game, Lune Café (`tools/export-check/lune-cafe/shuyi.ron`), is one;
- a game with `app.code` (the template and the examples) only for an icon
  change that shows at 24, 48 or 256 pixels and not in the window's 16, 32
  and 64: the rest is in the Rust file `app-info` writes, which cargo
  tracks, and a stale one is refused.

It takes a second export in one target folder, so a clean CI release is
safe, and CI's `identity.sh`, which exports the fixture once, can't see
it. **This is read from the code and from how cargo's fingerprints are
known to work. Nobody ran it:** step 1 does. 3049 (done) added the
resource and tested one export.

**An unchanged window icon can be called out of date.** `app_info::stale`
(`crates/cli/src/app_info.rs:502-518`) encodes each window icon again and
compares the PNG file's bytes. The pixels are stable (integers, ADR-0061),
but the compressed bytes belong to the `png` crate and its deflate, whose
versions come from the game's own lock file. A version that compresses
differently makes `check --target` and `app-info --check` fail for a
picture nobody changed. `frame_png/kept.rs:13` compares decoded pixels for
this very reason. Inferred too, not reproduced.

Two costs sit in the same functions: `app-info --check` decodes the icon
three times (`checked`, `files`, and `stale`, which calls `files` again),
and `run` rewrites every file even when it is equal, so cargo builds the
game again for nothing.

## Nick input

None.

## Scope

**In:**
- The linked object is named by what it is made of: `app-<16 hex digits of
  the SHA-256 of app.rc and app.ico>.o`. Changed inputs change the
  argument, so cargo links again; equal ones keep it, so a repeated
  export compiles nothing. The hash is of the inputs, not of the object,
  so it doesn't matter whether `windres` writes the same bytes twice.
- **Either order with 4812** (an export that asks for the fast graphics
  chip links an object too): if 4812 is done, its object is named the same
  way; if not, nothing to do (4812 names its own by this rule).
- `stale` decodes the PNG on disk and compares its size and pixels with
  those meant for it. A file that doesn't decode is stale.
- `app-info` writes only the files that differ, and says so when none
  does; the icon is decoded once a command where one decode is enough.
- An amendment of ADR-0061 §3, which says "compared byte for byte".
- A `Behaviour:` line for both.

**Out (do not do):**
- The other systems: macOS and Linux write the icon into the package after
  the build, each time.
- `codec::encode_png`'s settings.
- `app_info::files`: it is public and answers bytes. Keep it.

## Implementation steps

1. Reproduce the first one: export Lune Café for Windows with `--release`
   (the command is in `tools/export-check/identity.sh:31`), change
   `publisher` in `shuyi.ron`, export again, and look for the new text in
   the program, in UTF-16LE. Write what you found in the completion notes.
   If the new text is there, find out why, correct this ticket, and do
   only the second half.
2. `desktop.rs`: a pure `object_name(rc: &str, ico: &[u8]) -> String` over
   `crate::sha256::hex`. `windows_resource` renames `app.o` to it after
   `windres` and returns that path. `fresh(&work)` already empties the
   folder, so old objects don't pile up.
3. `app_info.rs`: a private list of what is wanted, each entry the Rust
   text or an icon's side and pixels. `files` encodes it, `stale` compares
   with it, and `run` uses one list for both.
4. `identity.sh`, its `windows` leg: after today's check, change the
   fixture's `publisher`, export again, restore the file (a `trap`), and
   read the new text back. Let `exported.rs`'s test take the publisher
   from a variable, with today's as its default. Write the seconds this
   adds to the leg in the completion notes: it compiles one small program
   again.
5. The ADR, and `docs/targets/desktop.md` if it names the object.

## Acceptance criteria

- [ ] Two identities that differ only in the publisher give two link
      arguments; so do two that differ only in one icon pixel. Equal ones
      give one.
- [ ] **Guard:** `identity.sh` exports the fixture twice with two
      publishers, and the second program holds the second.
- [ ] Two exports of one input still give the same `exposure-report.json`
      (`tools/export-check/ci.sh:25`).
- [ ] **Guard:** window icons encoded again at another compression level
      are not stale. One changed pixel is, and so is a file that doesn't
      decode (today's test at `app_info/tests.rs:486-491` passes
      unchanged).
- [ ] `app-info` run twice leaves the files' modification times alone.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `object_name`; `stale` over the three cases above, writing the
  other encoding with the `png` crate; `run` twice.
- Integration: CI's `export` job on Windows, through `identity.sh`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
