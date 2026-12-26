# ADR-0209: An argued exhaustive type's reason is checked: a comment covers its group, and the types argued before ADR-0195 are marked in a group that only shrinks

- **Status:** Accepted
- **Date:** 2026-12-11
- **Related tickets:** 3933 (this), 3934, 3935, 3936, 3937, 3938 (the
  reasons), 3904 (the `open` kind's removal)
- **Extends:** ADR-0195 §1 (an argued type's `//` reason is held by `cargo xtask api`)
- **Governs:** `crates/xtask/src/api/exhaustive.rs`, `tools/exhaustive.ron`

## Context

ADR-0195 §1 lets an exhaustive public type stay exhaustive when it is
argued: listed in `tools/exhaustive.ron` as `plain`, `closed` or
`private`, "with a `//` comment above its line that says why it can't
grow". Only prose asked for it: the ADR, the file's header and two
skills. `crates/xtask/src/api/exhaustive.rs` reads the file with `ron`,
which drops comments, so nothing failed an argued type with no reason.
`AGENTS.md` rule 14 asks for a guard, not a sentence.

On `main` at `406e47965` (2026-12-11), 529 argued paths, 353 type names,
had no comment over them: most were argued by 2096 and its followers
before ADR-0195 asked for a reason. A reason a reader can check needs its
writer to read the type: too many for one PR.

The file puts several paths on a line, a type's re-export paths
together, and a few reasons already head one line (2231's, the RFC 6902
one).

## Decision

1. **`cargo xtask api` reads the reasons.** `exhaustive::reasons` reads
   the file's text with its own tokenizer (strings, comments, newlines),
   since `ron` keeps no comment, and `api.rs`'s `run` adds its problems
   to the exhaustive check's. A unit test runs it over the real file, so
   `cargo test -p xtask` holds it too.
2. **A comment covers its group.** In a `plain`, `closed` or `private`
   list, a block of `//` lines that each start their line covers every
   path after it, on the same line or later ones, up to the next block, a
   blank line or the list's `]`. A path no block covers fails, and so
   does one under a block of empty `//` lines. A comment at a line's end
   and a `/* */` comment cover nothing. An `open` list's comments aren't
   read: `open` asks for no reason, and 3904 removes it.
3. **The gap is marked, and only shrinks.** A block whose first line
   starts `// Not argued yet` covers its group and is no reason. Each path
   it covers must have been under it in the base's file: a path the base
   gave a reason, listed `open` or didn't list fails. The rule doesn't
   apply with no base file, nor to a base with a bare argued path, which
   is from before the check (the base of 3933's own PR). Each marker names
   the ticket that argues its paths, one crate a ticket (3934 to 3937) and
   the small crates together (3938); the last removes the marker, and the
   check then fails a `// Not argued yet` comment.

## Consequences

- A new argued type, or one argued out of `open` (3904), lands only with
  a reason, and a reason removed fails at once.
- One reason may head several lines of like types, and a type's paths
  share it. So may a path appended to a group whose reason isn't true of
  it: the check sees that a reason is there, not that it is right. A
  reviewer reads it (CodeRabbit, ADR-0174), as before.
- Five tickets write the 353 reasons, or move the types that have none,
  before the first release (2005 waits for them).
- The tokenizer reads RON's shape only as far as the file uses it (a
  crate is a string before `: (`, a list a word before `: [`), so a file
  the reader misreads can parse; the unit test that compares its paths
  with `ron`'s catches that on the real file.

## Alternatives considered

- **A comment covers only the next line**: matches the few reasons the
  file had, but makes every group of like types (the image formats' unit
  structs) one long line, and the marker one comment a line, about 240.
- **The gap as a list of its own** (`unargued: [...]` beside the kinds,
  or another file): 529 paths written twice, and a path's kind and its
  standing apart.
- **Write every reason in this PR**: 353 types to read, about five PRs'
  worth (3933's Context).
- **A base comparison with no marker** (a path bare in the base may stay
  bare): nothing in the file shows what is left, and nothing ends it.
