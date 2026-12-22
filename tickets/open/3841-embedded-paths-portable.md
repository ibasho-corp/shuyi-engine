---
id: "3841"
title: "Refuse embedded paths that are one file, or no file, on another OS: NFC/NFD twins, Windows reserved names, trailing dots and reserved characters"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3841 — Refuse embedded paths that are one file, or no file, on another OS

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

`crates/embed/src/lib.rs:28-30` promises to refuse "two paths that
differ only by case, which are one file on Windows and macOS". The
promise is about one file on another OS, but `same_but_case`
(`lib.rs:216-229`) folds only with `to_lowercase`. These pass and break
on another OS:

- **NFC/NFD twins:** `café.png` written as `e` + U+0301 and as U+00E9
  are two files on Linux and one on APFS. **The counterexample:** a
  folder with both builds on Linux, and the macOS checkout keeps one.
- **Windows reserved names:** `con`, `aux.png`, `nul.txt`, `com1`,
  `lpt1` (any case, any extension) can't be created on Windows.
- **A trailing dot or space** (`a.`, `b `): Windows strips it, so two
  names become one or the file can't be opened.
- **Reserved characters** `<>:"|?*`, which Windows refuses.

Also, `matches` (`lib.rs:236-266`) reads a `**` part as "any number of
folders, none too", so `**/target/**` also matches a *file* named
`target`. No test or doc says whether that is meant.

The matcher's worst case is exponential, but only on a pathological
pattern a developer writes in their own build script: that half of the
lead was dropped.

## Nick input

None.

## Scope

**In:**
- `same_but_case` becomes `portable()`, with a new
  `Error::NotPortable(String, &'static str)` (`Error` is
  `#[non_exhaustive]`, so it is additive): twins found by NFC plus case
  folding; reserved device names, a trailing dot or space, and the
  reserved characters refused, each with its reason.
- NFC through a small table or `unicode-normalization` (MIT OR
  Apache-2.0, checked with `cargo deny`): `shuyi-embed` runs in build
  scripts and the `files!` macro only, so no game grows (`AGENTS.md`
  rule 13 does not apply; say so in the completion notes).
- Whether `dir/**` matches a file named `dir`: decided, documented on
  `matches`, and tested (default: it does not; a `**` at the end needs
  at least one part after the folder).

**Out (do not do):**
- Making the matcher linear.
- Checking paths of packs (3843).

## Implementation steps

1. In `crates/embed/src/lib.rs`, replace `same_but_case` with `fn
   portable<'a>(paths: impl Iterator<Item = &'a str>) -> Result<(),
   Error>`: per part, refuse a reserved name (the stem before the first
   dot, case-folded, in `CON PRN AUX NUL COM1-9 LPT1-9`), a trailing `.`
   or space, and `<>:"|?*` or a control character; then sort by
   `nfc(p).to_lowercase()` and refuse equal neighbours, as today.
2. Add `NotPortable` with its `Display`, and keep `SameButCase` for the
   case twins (or fold it in, if nothing outside matches it: check with
   `grep -rn SameButCase`).
3. In `matches`, make the decided rule hold, and say it in the doc.
4. Update the module doc's *Refused* line.

## Acceptance criteria

- [ ] Each rule has a pure unit test over a path list: the NFC/NFD pair,
      `aux.png`, `Con`, `a.`, `b `, `a:b` (the guard, `AGENTS.md` rule 14).
- [ ] One file-system test walks a folder holding the NFC/NFD pair and
      fails with `NotPortable` (skipped where the file system can't hold
      both, as on macOS).
- [ ] `matches("dir/**", "dir")` returns the decided answer, documented
      and tested.
- [ ] The completion notes have a `Behaviour:` line (more asset trees are
      refused at build) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-embed`'s clippy and tests pass locally.

## Tests required

- Unit: one per rule (above), and `matches` on `dir/**`.
- Integration: the file-system NFC/NFD test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
