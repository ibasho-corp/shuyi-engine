# ADR-0257: Every script run ends: one count of operations a run, and Rhai's packages picked one by one

- **Status:** Accepted
- **Date:** 2026-12-23
- **Related tickets:** 4322 (this), 2101 (the runtime), 2005 (the first
  release, which waits for it), 2189 (stack depth), 4327 (what `sort` and
  `dedup` do with an error), 2144 (a trace, helpers and imports)
- **Amends:** ADR-0093 §2 (the packages registered, without `CorePackage`); ADR-0093 §3 (the runtime counts a run's operations itself, a closure's with the rest); ADR-0093 §5 (a table over every function that takes a closure, and a count of each package's functions)
- **Governs:** `crates/script/`, `fuzz/script.dict`

## Context

ADR-0093 promises that a script's run always ends. A modder's script is
untrusted. Two holes in Rhai 1.27.0 as configured broke the promise, both
run on 2026-12-23:

- **Closures started the count again.** Rhai keeps the operations in its
  run-time state. A native function that takes a closure (`map`,
  `for_each`, `sort` and the others) calls it on a copy of that state and
  drops the copy, so each call had the caller's count to start from.
  `f(2)` of a function that calls itself from a `for_each` over 1,000
  items made a million calls and ended with a value. `f(5)` would make
  10^15.
- **`sleep`.** `CorePackage` holds `LanguageCorePackage`, whose `sleep`
  blocks the thread for as long as the script asks. `no_time` doesn't
  remove it, and disabling the word doesn't either: `Fn("sleep").call(5)`
  names it in a text.

That package also brings `exit`, `take`, `parse_json`, value tags and
`get_fn_metadata_list`, which ADR-0093 never decided on, and
`BasicFnPackage` a closure's `name`. The list and the name show a hash
whose seed is drawn when Rhai is compiled, so two builds of one game gave
different values.

## Decision

1. **One count a run.** `Runtime` keeps the operations spent in a cell of
   its own, which Rhai's `on_progress` callback adds one to for each
   operation, on whichever copy of the state it happens. Past
   `Limits::operations` the callback ends the run. `run` and `call` set it
   to 0 first, so each has the whole limit.
2. **Past the count, the answer is `Limit::Operations`,** whatever the
   evaluation gave. Rhai's `sort` and `dedup` drop their closure's error,
   so a run can end with a value, or with another error, after the count
   tripped. The error keeps its place when it has one.
3. **Rhai's own `set_max_operations` stays as a second stop**, one above
   the runtime's. At the same number Rhai would stop first, inside a
   closure, without the runtime's count passing its limit, and `sort`
   could hide it.
4. **The packages are registered one by one:** `ArithmeticPackage`,
   `BasicStringPackage`, `BasicIteratorPackage`, `LogicPackage`,
   `BasicArrayPackage` and `BasicMapPackage`. `CorePackage`,
   `LanguageCorePackage` and `BasicFnPackage` never are. `Fn("name")`,
   `.call(…)`, `.curry(…)` and closures are the language's own and stay.
5. **Two tests guard it.** One puts a closure that never ends, one called
   too often and one that calls another through every function of those
   packages that takes one. The other holds how many functions each
   package has, so a new Rhai version that adds one fails until someone
   has read it, and an ADR amends this one if the script may use it.
6. **The default stays 100,000 operations.** Measured on Nick's machine
   (Windows 11, release, thin LTO), median of 41 runs:

   | What | Operations | Time |
   | --- | --- | --- |
   | `map` or `filter`, 1,024 items, with building the list | 15,372 | 1.3 ms |
   | `sort` with `a - b`, the same | 50,094 | 4.9 ms |
   | `sort` with an `if` of three branches, the same | 94,178 | 5.9 ms |
   | A plain loop, stopped at the limit | 100,000 | 2.3 ms |
   | A loop of `map`s, stopped at the limit | 100,000 | 15 ms |
   | A loop copying a list of 1,024, stopped at the limit | 100,000 | 370 ms |

   A full default list sorts within it. A list of maps can't be that long:
   `map_entries` counts the maps inside it, so it holds 256 fields.
7. **The fuzz job's `script` target gets a dictionary**,
   `fuzz/script.dict`: the names a script can call and those it can't.

## Consequences

- A run ends whatever its closures do, and no function waits.
- **Not counted:** what one native function does over a list or a text
  (`==`, `contains`, a copy). The size limits bound each to 1,024 items by
  default, so a script written to be slow takes up to about half a second,
  not a few milliseconds.
- A rule that did much in closures may now reach the limit, and a game
  raises `Limits::operations` for it.
- The callback costs about 3 ns an operation: ADR-0093's loop of
  1,000,000 (3,000,006 operations) went from 75 to 81 ms, 8% (the median
  over 14 processes of each one's fastest run; the machine was busy, and
  the two fastest runs of all were 69 and 78 ms).
- A script that used `exit`, `take`, `parse_json`, `x.tag` or a closure's
  `name` fails. `return` and `throw` end a script early.
- Moving Rhai's version may fail the count test: that is its use.

## Alternatives considered

- **Rhai's `atomic_ops_count`**, a `cfg` that shares the count: the
  published crate sets it nowhere, and a `cfg` is a flag of the final
  build, which every game would have to pass.
- **Disabling `sleep` by name:** `Fn("sleep")` gets around it, and the
  next function Rhai adds isn't on the list.
- **Keeping `CorePackage` and registering our own `sleep` over it:** the
  same, a list of what to refuse where a list of what to allow is safe.
- **Rhai's `metadata` feature** to compare the functions' names instead of
  their number: Cargo would unify it into the crate's test build, which
  would then test another engine than the one shipped.
- **A time limit:** the same script would stop at different places on
  different machines.
