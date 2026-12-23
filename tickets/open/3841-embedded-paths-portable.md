---
id: "3841"
title: "Refuse embedded paths that are one file, or no file, on another OS: NFC/NFD twins, Windows reserved names, trailing dots and reserved characters; and a reserved name for the save folder"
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

# 3841 — Refuse embedded paths, and a save folder's name, that are one file, or no file, on another OS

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

**The save folder has the same hole.** `check_storage`
(`crates/cli/src/app_info.rs:342`) says it checks that a name "can name a
folder on every system", but it reads only the characters and the two
ends: `aux`, `nul` and `com1` pass. With no `storage` the app's id names
the folder, and `check_id` (`:306`) takes `com1.studio.game`, whose stem
before the first dot is reserved. `data_dir`
(`crates/app/src/storage/native.rs:171`) joins the name to `%APPDATA%`, so
the game may keep no save on Windows. That failure is inferred from done
ticket 3404's CI log (`nul/a`, os error 3), not reproduced for these
names. `shuyi new` checks an id with `check_id` alone: `storage_of`
(`crates/cli/src/contract/new.rs:522`) returns early with no `--storage`.

Amended 2026-12-22 (audit): the reserved-name rule becomes one public function, and the save folder's check and `shuyi new` use it too.

## Nick input

None.

## Scope

**In:**
- `same_but_case` becomes `portable()`, with a new
  `Error::NotPortable(String, &'static str)` (`Error` is
  `#[non_exhaustive]`, so it is additive): twins found by NFC plus case
  folding; reserved device names, a trailing dot or space, and the
  reserved characters refused, each with its reason.
- The device-name rule is one public function of `shuyi-embed`, on one
  part of a path (`is_device_name(part: &str) -> bool`; name to taste).
  `shuyi-cli` depends on that crate already. `check_storage` calls it, and
  so does the test helper `writable_everywhere`
  (`crates/cli/src/export/disclosure/tests.rs:676`), in place of its own
  list.
- `shuyi new` runs `check_storage` on the id too when no storage is given,
  in `storage_of` and in the wizard's id question
  (`crates/cli/src/contract/new/prompts.rs:216`).
- NFC through a small table or `unicode-normalization` (MIT OR
  Apache-2.0, checked with `cargo deny`): `shuyi-embed` runs in build
  scripts and the `files!` macro only, so no game grows (`AGENTS.md`
  rule 13 does not apply; say so in the completion notes).
- Whether `dir/**` matches a file named `dir`: decided, documented on
  `matches`, and tested (default: it does not; a `**` at the end needs
  at least one part after the folder).

**Out (do not do):**
- Making the matcher linear.
- Checking paths of packs (3831).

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
5. Call the device-name function from `check_storage` and
   `writable_everywhere`, and `check_storage` from the two places of
   `shuyi new`.

## Acceptance criteria

- [ ] Each rule has a pure unit test over a path list: the NFC/NFD pair,
      `aux.png`, `Con`, `a.`, `b `, `a:b` (the guard, `AGENTS.md` rule 14).
- [ ] One file-system test walks a folder holding the NFC/NFD pair and
      fails with `NotPortable` (skipped where the file system can't hold
      both, as on macOS).
- [ ] `matches("dir/**", "dir")` returns the decided answer, documented
      and tested.
- [ ] `check_storage` refuses `aux`, `Con`, `nul.saves` and
      `com1.studio.game`, and takes `console`, `com0` and `com.example.a`.
- [ ] `shuyi new --id com1.studio.game` with no `--storage` is refused,
      naming the id.
- [ ] The completion notes have a `Behaviour:` line for each (more asset
      trees are refused at build; an app whose save folder would be a
      device's name fails `check --target` and `app-info`) and a `Guard:`
      line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the clippy and tests of `shuyi-embed` and
      `shuyi-cli` pass locally.

## Tests required

- Unit: one per rule (above), and `matches` on `dir/**`; the names above
  in `the_storage_names_one_folder`; `shuyi new` with a reserved id.
- Integration: the file-system NFC/NFD test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
