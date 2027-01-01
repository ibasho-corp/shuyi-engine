---
id: "4298"
title: "`cargo xtask contract` finds an answer that can now be another type, compares what stands beside a union, and counts from where the branch left main"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/xtask/src/contract.rs", "crates/xtask/src/contract/compat.rs", "docs/contract.md"]
---

# 4298 — The contract's break check misses no break and invents none

## Context

From the audit of 2026-12-22; two auditors found the first part apart. Read
in the code, not run. Nothing is known to have slipped through.

People's agents and scripts read the tool contract over MCP and `--json`.
[ADR-0150](../../docs/adr/0150-the-contracts-version-rises-only-on-a-break.md)
promises them that a field keeps the types it had, that an answer may gain
only *tagged* variants, and that what the check can't prove safe counts as
a break. CI's `api` job and `cargo xtask contract` hold that through
`contract::compat`. Three kinds of change pass it:

1. **A new type in an answer, written as a union.** `variants`
   (`crates/xtask/src/contract/compat.rs:314-325`) reports a new variant of
   an answer only when it is `null`. An old `{"type": "integer"}` has the key
   `#0`, a new `{"anyOf": [{"type": "integer"}, {"type": "string"}]}` has
   `#0` and `#1`, and nothing is reported. The same change written
   `{"type": ["integer", "string"]}` is reported by `types`. An integer that
   becomes "an integer or the word `auto`" (key `="auto"`) passes too. The
   one answer built like this today is `ExportResult`
   (`crates/cli/src/contract/export.rs`, `#[serde(untagged)]`, three
   shapes).
2. **Anything beside a union.** `node` returns right after `variants`
   (`:156-159`), so `properties`, `required` and `type` on the same object
   are never compared. A struct with a flattened enum gives that shape. No
   checked-in schema has it today, so this one is latent.
3. **Two variants with one key.** `keyed` (`:330-339`) collects into a
   `BTreeMap`, so only the last of them is compared.

The local command is also wrong in two ways (CI resolves its base first, so
CI isn't):

4. **It compares with `main`'s tip.** `contract_check`
   (`crates/xtask/src/main.rs:1191-1207`) defaults to `origin/main`. On a
   branch behind `main`, a field `main` gained since reads as "the field is
   gone", and the command orders a raise of `VERSION` that CI then refuses.
5. **A base it can't read passes.** `base_schemas` (`contract.rs:79-97`)
   gives `None` on any git or JSON failure, and a mistyped `--base` prints
   `no break of a client`.

2088 (done) wrote the check. Its tests cover tagged variants and `null`.

## Nick input

None.

## Scope

**In:**
- **A new variant of an answer passes only when all three hold:**
  - it is *named*: its key is a tag (`kind="music"`), one field (`{Move}`),
    or it is a `const` or an `enum` of values;
  - every old variant but `null` was named too;
  - its JSON type is one the old union could already have.

  Otherwise it is a break: `it can now be another shape: <key>`. So a new
  tagged variant and a new value of a list still pass, a string enum that
  gains several values included. An integer that may now be a string or a
  word is a break, and so is a fourth untagged shape of `ExportResult`. The
  last could be argued additive; ADR-0150's wording is the conservative one.
- **Siblings of a union** go through `types`, `values`, `properties`,
  `items` and the other keywords, then `variants`. When only one side is a
  union, only the keywords that stand beside the union are compared, so
  `$ref` to `anyOf: [$ref, null]` still gives its one break,
  `it can now be null` (`an_option_made_of_a_field_breaks_an_answer`).
- **`keyed` drops nothing:** a key met twice takes its place as a suffix.
- **The base** of the local command is where the branch left it, through
  `pr_base::pr_base` (3940), pending merges included. When `origin/main`'s
  `VERSION` is above that base's, it prints a warning: `main` raised it
  since, so merge `main` before you choose the number.
- **A base that can't be read is an error** that names the revision or the
  file. Only a base with no `crates/cli/schemas` is "not compared", and the
  command says so in place of "no break".
- `docs/contract.md`'s step 3 (*Changing an input or an answer*) and the
  command's usage say what it compares with.

**Out (do not do):**
- What an input or a `Side::Validated` answer may gain. The fixes of
  siblings and of double keys hold for them too, and are tested on them.
- `cargo xtask api`'s own base (4213 does it).

**Either order with 4213:** if 4213 is done, take the default base from its
`default_base` and git from its runner; if not, call `pr_base` as today's
other callers do, and 4213 moves the call with its allowed entry.

**Either order with 4027:** if 4027 is done, `compat`'s tests are a table:
add rows; if not, write the new cases as one table, which 4027 keeps.

**From 4701 (done, ADR-0320):** `check` also compares `versions.json`'s
lines with the base's (`compare_lines`). `base_schemas` keeps passing over
the file, and the base's lines are read from the same base as its schemas.

## Implementation steps

1. Write the first two acceptance boxes' cases as a table, and see the
   breaks among them pass unreported.
2. `compat.rs`: a `Variant` (key, named, types) in place of the bare
   string key, then the rule in `variants`, then `node`'s siblings.
3. `contract.rs`: `base_schemas` returns `Result<Option<…>, String>`. Ask
   `git rev-parse --verify <base>^{commit}` first, then `ls-tree`. `check`
   puts the error in `Checked::error`.
4. `main.rs`: the base and the warning.
5. Replay it: for each commit in `git log --first-parent -40 --
   crates/cli/schemas`, compare the schemas with its parent's. List each new
   verdict in the notes, and say for each whether the promise was broken. A
   false one is fixed in the rule, not by an exception.

## Acceptance criteria

- [ ] Each of these is a break of an answer: integer to integer or string;
      integer to integer or `"auto"`; integer to integer or an object with
      one field; three untagged objects to four; a field removed beside a
      `oneOf`; a field removed from the first of two variants with one tag.
- [ ] None of these is: a new tagged variant beside tagged ones; a new
      `const` in a `oneOf` of consts; an enum variant that gains values.
- [ ] **Guard:** for any answer schema of the property's generator, adding a
      variant of a basic type it didn't have gives at least one break,
      whether it is written in `type`, `anyOf` or `oneOf`.
- [ ] On a scratch repository whose branch is behind `main`, a field `main`
      gained is no break, and a raise on `main` is warned of.
- [ ] `--base nosuch` fails and names it.
- [ ] `the_checked_in_schemas_break_nothing_against_themselves` passes, and
      the notes give step 5's list.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: the table above, on `Side::Answer`, and the sibling and double-key
  rows on `Side::Input` and `Side::Validated`.
- Property: the guard, over basic types, consts and one-field objects.
- Integration: the scratch repository and the unreadable base.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
