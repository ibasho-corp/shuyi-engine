---
id: "4327"
title: "A script's own sort and dedup report the closure's error, and no text a script makes depends on the build"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4322"]
nick_input: none
completed:
---

# 4327 — A script's sort reports its error, and no text depends on the build

## Context

Found by the audit of 2026-12-22, read in Rhai 1.27.0's source (the locked
version), not run. `shuyi-script` promises that a script's error is a value
with its line (`crates/script/src/error.rs:1`) and that the same script on
the same view gives the same values everywhere
([ADR-0093](../../docs/adr/0093-scripted-rules-rhai-integer-only-with-no-clock-no-luck-no-files-and-limits-views-in-and-values-out-by-serde.md)
§5). Two places in Rhai break this.

**1. Sorting with a closure swallows its errors.** `sort_by`
(`packages/array_basic.rs:1568-1608`, registered as `sort` and `sort_by`,
and called by `order` and `order_by`, 1870-1879):
- drops the closure's error with `.ok()` and compares the two items' Rust
  `TypeId`s instead (1577-1584). For items of one type that says "equal",
  so `units.sort(|a, b| a.hpp - b.hpp)`, with its misspelt field, leaves
  the list as it was, with no error;
- for items of different types, that order follows `TypeId`, which may
  differ between two builds;
- may panic inside Rust's `slice::sort_by` when the order isn't
  consistent. Rhai catches it natively, but `wasm32-unknown-unknown`
  aborts on a panic. The forms at risk are `|a, b| a.hp <= b.hp` (which
  Rhai's own doc describes, 1547-1548) and a closure that fails part way.
  Nobody has reproduced a panic.

`|a, b| a.hp < b.hp` is not broken: it sorts stably today, and must keep
its result. `dedup` with a closure (1314-1326) swallows the error the same
way and reads it as "not equal".

**2. A closure's text holds a hash of the build.** A closure is named
`anon$` and 16 hex digits of an `ahash` (`parser.rs:3900-3902`) whose keys
are drawn when Rhai is compiled, since no seed is set
(`func/hashing.rs:57-63`). 4322 takes out the functions that hand the name
over. It still gets out through `f.to_string()`, `` `${f}` ``, a list or a
map holding a closure turned into text (`packages/string_basic.rs:117-176`,
248-291), `to_json` (`api/json.rs:181-190`), and an error's message. A rule
that compares such a text plays differently on Windows and on the web. No
natural rule does that, so this half is small. The property test and the
fuzz driver can't see it: they run a script twice in one process, where the
seed is the same.

Fixing Rhai's seed isn't enough: `ahash` has a second algorithm on targets
with AES instructions, so one seed gives two hashes.

No earlier ticket fixed this class: 2101 wrote the module, and its golden
scripts neither sort nor turn a closure into text.

## Nick input

None.

## Scope

**In:**
- Our own `sort`, `sort_by`, `order`, `order_by` and `dedup` that take a
  closure, over Rhai's.
- A fixed text for a closure in every route above that we can reach.
- A test that runs scripts under two seeds and compares.

**Out (do not do):**
- `sort()`, `sort_desc()`, `order()` and `dedup()` without a closure: they
  compare values of one type, or refuse.
- The operation limit and the packages registered (4322 does it).
- A change in Rhai itself, or a fork of it (`AGENTS.md` rule 12).

## Implementation steps

1. Reproduce: tests of the misspelt field, of a mixed list, and of `<=`
   over 1,000 items with many equal ones, on x64. Note which fail today.
2. Write `crates/script/src/sort.rs`: a stable merge sort over
   `Vec<Dynamic>` that calls the closure through `FnPtr::call_raw` with
   the `NativeCallContext`, and stops at the first error, which it returns
   as it is. It never panics, whatever the closure answers. How it reads
   the answer to `(left, right)`:
   - an integer: above 0 takes `right` first, else `left`;
   - a bool: `true` takes `left` first. On `false` it asks
     `(right, left)`: `true` takes `right`, `false` means equal, so
     `left`. Both `<` and `<=` then sort stably;
   - anything else: an error saying a comparison gives a number or a bool.
3. Register the five on the engine in `Runtime::new`, for a list and an
   `FnPtr`. Rhai looks up functions registered on the engine before
   packages (`func/func_call.rs:350-355`). `sort`, `sort_by` and `dedup`
   change the list in place, only when no call failed. `order` and
   `order_by` give a new list.
4. Register `to_string` and `to_debug` for an `FnPtr`, giving `Fn`. Lists
   and maps go through `to_debug` by name (`print_with_func`), so they
   should follow; check each with a test. Register our own `to_json` for a
   map, or refuse a closure in it, whichever is shorter.
5. In `error.rs`, replace `anon$` and its digits by `a closure` in every
   message.
6. `catch (e)` hands a script a map whose `function` may be the name
   (`eval/stmt.rs:783`, `types/error.rs:411-417`). Rhai builds it itself.
   If no hook reaches it, say so in the ADR and in the crate docs, and
   leave it out of the test below by name.
7. A test binary, `crates/script/tests/seeds.rs`: it starts itself twice as
   a child process, each child setting another seed with
   `rhai::config::hashing::set_hashing_seed` before anything else, runs a
   table of scripts and the golden fixtures, and prints the values. The
   parent compares. It is ignored on wasm32, which has no processes.
8. Amend ADR-0093 §5 through the `write-adr` skill: what a closure's text
   is, and what remains.

## Acceptance criteria

- [ ] `sort`, `sort_by`, `order`, `order_by` and `dedup` with a closure
      that reads a missing field, divides by zero, throws or loops forever
      give that error, with the closure's line, and the list is unchanged
      where the script catches it: the guard, one table over all five.
- [ ] `|a, b| a < b`, `|a, b| a <= b` and `|a, b| a - b` over lists of
      small integers paired with their places give the order of Rust's
      stable `sort_by_key` (property test).
- [ ] A closure that answers at random gives `Ok` with a permutation of
      the list, natively and in the `determinism` job on wasm32.
- [ ] A closure that answers a string is an `ErrorKind::Run`.
- [ ] Sorting 1,024 integers with `|a, b| a - b` stays within the default
      operation limit.
- [ ] `tests/seeds.rs` passes, and fails when step 4's `to_string` is
      taken out (the PR says it was tried).
- [ ] The golden table is unchanged.
- [ ] The notes have a `Behaviour:` line for each change a script sees (an
      error where a list stayed unsorted; a closure's text) and a `Guard:`
      line naming the table and `tests/seeds.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-script`'s clippy and tests pass locally.

## Tests required

- Unit: the error table; each route by which a closure becomes text.
- Property: the three comparisons against Rust's stable sort; the random
  comparison.
- Integration: `tests/seeds.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
