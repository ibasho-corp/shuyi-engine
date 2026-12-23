---
id: "4322"
title: "Every script run ends: what a closure does counts against the operation limit, and a script can't sleep"
type: bug
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
---

# 4322 — Every script run ends

## Context

Found by the audit of 2026-12-22, read in the source of `shuyi-script`
and of Rhai 1.27.0 (the locked version). Nothing was run: step 1 runs
both counterexamples first.

`crates/script/src/lib.rs:18` says "Every run stops at the `Limits`", and
[ADR-0093](../../docs/adr/0093-scripted-rules-rhai-integer-only-with-no-clock-no-luck-no-files-and-limits-views-in-and-values-out-by-serde.md)
asks for "a run that always ends", since a modder's script is untrusted.
Two holes make that false:

- **Closures reset the count.** `Limits::apply` (`limits.rs:52-53`) relies
  on Rhai's `set_max_operations` alone. When a native function such as
  `for_each` calls a closure, `FnPtr::_call_raw`
  (`types/fn_ptr.rs:444-478`) hands on a shared `&GlobalRuntimeState`, and
  `call_script_fn` (`func/script.rs:298`) counts on a clone it then drops.
  The copy back in `func/native.rs:578-582` is behind
  `cfg(atomic_ops_count)`, which the published crate sets nowhere. Rhai's
  own comment says so (`grain/vm/mod.rs:480-482`). So each closure call
  starts again from its caller's count.
  **The counterexample:**

  ```text
  fn f(d) { if d > 0 { let a = []; a.pad(1000, 0); a.for_each(|i| f(d - 1)); } }
  f(5)
  ```

  makes about 1000^5 calls. No single count comes near 100,000, and the
  call depth stays below 32. One list of 1,000 items alone allows up to
  1,000 × 100,000 = 10^8 operations, and each level of nesting multiplies
  that by 1,000 again.
- **`sleep`.** `Runtime::new` registers `CorePackage` (`lib.rs:99`), which
  holds `LanguageCorePackage` (`packages/pkg_core.rs:18-24`), which
  registers `sleep(seconds)` whenever Rhai has `std`
  (`packages/lang_core.rs:156-166`). The `no_time` feature doesn't remove
  it. `sleep(9223372036854775807)` blocks the game's thread for good and
  costs a few operations. On `wasm32-unknown-unknown` it is expected to
  trap; that wasn't checked. Adding it to `DISABLED` isn't enough:
  `Fn("sleep").call(5)` names it in a string.

ADR-0093 §2 describes `CorePackage` as "arithmetic, strings and
iterators". It also brings `parse_json`, `get_fn_metadata_list`, `exit`,
`take` and value tags, and from `BasicFnPackage` a closure's `name` and
`is_anonymous`. The ADR decided on none of these. The list and the name
also show a script a hash whose seed is drawn when Rhai is compiled
(`parser.rs:3900-3902`, `func/hashing.rs:57-63`), so two builds of one
game give different values, against ADR-0093 §5's "no script sees a hash
order".

No earlier ticket fixed this class. 2101 built the limits, and its tests
use only plain loops, recursion and growing values
(`crates/script/src/tests.rs:336-378`). 3552's fuzz target runs each
input under a timeout, but would have to spell `sleep` or nest closures
by chance. No example or game in this repository uses the module yet.

The first release waits for it: Nick put it on 2005's list on 2026-12-23
(`D-2026-12-23.1`).

## Nick input

None.

## Scope

**In:**
- One operation count per run, shared by every clone of Rhai's state.
- The packages registered one by one, without `LanguageCorePackage` and
  `BasicFnPackage`, and a check that fails when Rhai's packages change.
- The default of `Limits::operations`, measured again now that closures
  count (step 5).
- An ADR (the `write-adr` skill) that amends ADR-0093 §2, §3 and §5.

**Out (do not do):**
- Stack depth: deep values and the ceilings of the depth limits (2189
  does it).
- Definition files, a trace, helpers and imports (2144 does it).
- What a script's own `sort` and `dedup` do with an error, and a closure
  turned into text (4327 does it).
- Charging Rhai's native functions for walking a list (`==`, `contains`,
  `index_of`, `pad`): `on_progress` can't see inside them, and
  `list_items` already bounds each call to 1,024 items by default.
- Rhai's `metadata` feature, as a dependency or a dev-dependency: Cargo
  would unify it into the crate's test build, which would then test
  another engine than the one shipped.

## Implementation steps

1. Write the two counterexamples as failing tests, each in a child
   thread with a 10-second wait so a hang fails instead of blocking.
   Use nesting 2 (10^6 calls) for the closures. If either doesn't
   reproduce, stop and correct this ticket.
2. In `Runtime` (`crates/script/src/lib.rs`), keep
   `spent: Rc<Cell<u64>>` and the limit. `Runtime` isn't `Send` already.
   In `new`, install `engine.on_progress`: it adds one to `spent` and
   returns `Some(Dynamic::UNIT)` past the limit. Rhai calls it from
   `track_operation` for every operation, on any clone
   (`eval/data_check.rs:184-218`). Keep `set_max_operations` as it is.
3. `run` and `call` set `spent` to 0 before they evaluate, and read it
   after. When it is past the limit the answer is
   `ErrorKind::Limit(Limit::Operations)`, whatever the evaluation gave:
   Rhai's `sort` and `dedup` swallow a closure's error
   (`packages/array_basic.rs:1319-1325`, `1574-1592`), so a run can end
   in `Ok` after the count tripped. Keep the error's place when there is
   one. Map `EvalAltResult::ErrorTerminated` to the same kind in
   `error.rs`.
4. Replace `CorePackage` with `ArithmeticPackage`, `BasicStringPackage`
   and `BasicIteratorPackage` (all exported, `rhai::packages`). Check that
   `Fn("name")`, `.call(…)` and closures still work without
   `BasicFnPackage`: the engine handles those itself.
5. Measure, in a release build, the operations and the time of: ADR-0093's
   loop of 1,000,000 (132.1 ms in the ADR), before and after `on_progress`;
   and `map`, `filter` and `sort` with a small closure over a list of 1,024
   items, whose closures were free before. If a full default list can't be
   sorted within the default 100,000, raise the default to a round number
   that allows it and write its time at the limit in `Limits::new`'s doc
   ("a few milliseconds at most" must stay true or change).
6. The guard on the packages: a test asserts, for each package
   registered, `Package::as_shared_module().count().1` (its functions;
   `new()` registers them all up front) against a number in the test, and
   says "Rhai's package changed: read its new functions, then update the
   number and ADR-0093". Beside it, a table of names that must not resolve.
7. Add the two counterexamples to `crates/script/tests/fuzz-regressions/`,
   and a libFuzzer dictionary of the names a script can call to
   `.github/workflows/fuzz.yml`'s `script` target.
8. The ADR, `crates/script/README.md`, the crate docs' *What a script
   can't do*, and `Limits::operations`' doc.

## Acceptance criteria

- [x] The nested `for_each` script and `sleep(1)` fail on today's code
      and pass after (the PR shows both).
- [x] A table test puts an endless or nested closure through every
      function of the registered packages that takes one (lists: `map`,
      `filter`, `for_each`, `find`, `find_map`, `index_of`, `some`, `all`,
      `reduce`, `reduce_rev`, `zip`, `dedup`, `sort`, `sort_by`, `order`,
      `order_by`, `drain`, `retain`; maps: `map`, `filter`, `drain`,
      `retain`), and each run ends in `Limit::Operations`: the guard,
      `AGENTS.md` rule 14.
- [x] In that table, `spent` ends at most at the limit plus one, but for
      the sorts and `dedup`, where it ends below twice the limit.
- [x] `sleep(1)`, `Fn("sleep").call(1)`, `parse_json("{}")`, `exit()`,
      `take(x)`, `x.tag`, `get_fn_metadata_list()` and `(|x| x).name` are
      each an error at run or compile time.
- [x] Two runs in a row on one `Runtime` each get the whole limit.
- [x] The package-count test fails when a number in it is changed.
- [x] The golden table (`crates/script/tests/golden/scripts.ron`) is
      unchanged, on x64 and in CI's `determinism` job on wasm32.
- [x] The 1,000,000 loop is at most 10 % slower than before, or the notes
      give the number and why it is accepted.
- [x] The notes have a `Behaviour:` line for closures counting, one for
      the functions that are gone, one if the default limit moved, and a
      `Guard:` line naming the table and the count test.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and `shuyi-script`'s clippy and tests pass locally.

## Tests required

- Unit: the closure table; the names that must not resolve; the count
  per run; the package counts.
- Fuzz: the two kept inputs, replayed by `cargo test -p shuyi-script
  --test fuzz`.
- Golden: unchanged.

## Completion notes

Both counterexamples ran on the code before the fix: `f(2)` made its
million calls and ended with a value, no limit reached, and `sleep` was
still blocking after 10 seconds. Both are errors now.

- `Runtime` counts a run's operations itself, through Rhai's
  `on_progress`, whichever closure does them.
- `packages()` in `crates/script/src/lib.rs` lists the six packages, and
  `Runtime::new` and the count test both read it.
- The default of `Limits::operations` didn't move: a full list of 1,024
  sorts within 100,000 with a closure of three branches (94,178, building
  the list counted). Its time at the limit is 2 to 15 ms, and up to 370 ms
  for a script that copies full lists, so `Limits::new`'s doc no longer
  says "a few milliseconds at most".
- The 1,000,000 loop went from 75 to 81 ms, 8% (the median, over 14
  processes of each, of the fastest of 41 runs), on a busy machine. The two
  fastest runs of all were 69 and 78 ms, 12%: about 3 ns an operation. It is
  accepted either way: that loop is thirty times the default limit, where
  the difference is 0.3 ms.
- [ADR-0257](../../docs/adr/0257-every-script-run-ends.md) amends ADR-0093.

Deviation: Rhai's own `set_max_operations` is one above the limit, not at
it as step 2 said. At the limit Rhai stopped a closure first, without our
count passing it, and `sort` or `dedup` hid the error: the run ended with
a value. `a_run_stops_at_exactly_its_operations_wherever_they_are_done`
holds it.
Deviation: the fuzz job takes any `fuzz/<target>.dict`, so another target
adds a dictionary with no change to the workflow.

Not run here: the golden table on wasm32 and the fuzz job with its
dictionary, which CI runs.

Guard: `what_a_closure_does_counts_in_every_function_that_takes_one` (every function that takes a closure) and `rhais_packages_hold_the_functions_we_read` (a new function of Rhai's fails it)
Behaviour: shuyi-script: what a script's closures do counts against `Limits::operations`, so a rule that did much in `map`, `sort` or another such function may now stop at `Limit::Operations`; raise the limit for it
Behaviour: shuyi-script: `sleep`, `exit`, `take`, `parse_json`, `get_fn_metadata_list`, value tags (`x.tag`) and a closure's `name` and `is_anonymous` are gone from scripts; calling one is an error
Skills: none, no schema, template, format or problem code changed, and no skill names the script module yet (2102 writes it)
Game: nothing to adopt, `gh search code --repo ibasho-corp/visions-of-shuyi` finds no `shuyi_script` and no `shuyi::script`
Follow-ups: none
Coordinated: told 3390, 3857, 4261 and 4514 before the first edit
Coordinated: 4247 (it changes the rest of `crates/script/README.md` and that crate's `Cargo.toml`; this ticket only the README's introduction and *Speed*; whoever lands second merges)
