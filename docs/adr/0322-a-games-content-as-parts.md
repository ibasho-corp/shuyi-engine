# ADR-0322: A game's content is a list of functions, each part named by its type and ordered by its arguments

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 3891 (this), 3876 (every loader's errors as
  `ContentErrors`), 3894 (a file new in a folder a part listed)
- **Extends:** ADR-0071 §3 (many values that read each other, reloaded
  together)
- **Governs:** `crates/assets/src/content_parts.rs`,
  `crates/assets/src/content_parts/`

## Context

- The engine reads one value well: `Formats` decodes a file, `TableSet`
  reads rows that name each other, `Hot<T>` decodes one value again, and
  `Start::in_steps` spreads a load over frames.
- A game past the short path has values checked against values: shops
  against items, festivals against shops and a calendar. By hand it writes
  the order of its loaders, the skipping of those whose input failed, the
  same order a second time in steps, and a reload that reads everything.
  One audited game does this for about 20 loaders.
- All four follow from one fact, which value reads which, and a loader
  function's signature says it already.
- ADR-0071 rejected a store of handles: a game keeps its data in its own
  types.

## Decision

### 1. A part is a function, and its arguments are what it reads

```rust
let parts = ContentParts::new()
    .part(load_items)     // fn(&Bundle) -> Result<Items, Vec<ContentError>>
    .part(load_shops)     // fn(&Bundle, &Items) -> Result<Shops, …>
    .check(shops_sell)    // fn(&Items, &Shops) -> Vec<ContentError>
    .build()?;
let loaded = parts.load(&bundle)?;
let items: Arc<Items> = loaded.get();
```

Two traits, `PartFn` and `CheckFn`, hold for functions and closures of up
to eight parts, by one macro. Functions and values are `Send + Sync`, as a
value is an `Arc<dyn Any + Send + Sync>`.

### 2. A part is named by its type

The type is what the compiler already checks at both ends: what one
function gives and what another takes. So a list has one part of each type,
and a game wraps a second `Vec<String>` in a type of its own. `build` knows
the whole list, and refuses a type made twice, one nothing makes, and a
circle (`BadParts`), by name, before any file is read.

Parts run in the order their arguments need, the earliest in the list first
among those that can. Problems are told in the list's order.

### 3. What reads a part that failed doesn't run

`LoadProblems` has the `errors` of those that ran, an equal one once, and
the names of those `skipped`. A check's warning
(`ContentError::as_warning`) fails nothing, and is in `Loaded::warnings`. A
part that fails with an empty list gets an error that says so.

### 4. One engine for the load, its steps and the reload

`load` is `start(..).finish()`, and a reload is the same run over fewer
parts with the old values in place, so the three can't differ. A step runs
one part or check, or one step of a part added with `part_in_steps`, whose
function gives a closure. The closure borrows nothing from the arguments:
it outlives the call.

### 5. A reload is all or nothing

`Loaded::reload` runs again the parts that asked for a changed file, found
or not (ADR-0071 §3), and all that reads them. Values that were checked
against each other change together, so one problem keeps every old value.
The changed paths of a failed reload count as changed at the next one: the
part that read one well was thrown away with the rest. It needs `std`, as
the read log does.

### 6. No store

Values are handed out as `Arc<T>`. `Loaded` keeps its own only to reload
the parts that read them, and a value handed out never changes. Which new
values a running game takes over is the game's: `reload` says which are new.

### 7. What is left to the others

`Formats` decodes a file, and a part's function calls it. `TableSet` is one
part. `Hot<T>` stays the way to follow one file that nothing else reads.
`BasicData` stays as it is: its files are apart, and a broken keymap must
not hold back a good palette, which §5 would do.

## Consequences

- A new data file is one function and one line.
- A second part of one type needs a wrapper type.
- A part that lists a folder isn't run again for a file new in it, nor one
  that only asked `Bundle::has` about it: 3894.
- A part's function keeps what else it needs (a `Formats`) by being a
  closure, which names its arguments' types.
- A function returning `impl FnMut()` for `part_in_steps` adds `+ use<>`.

## Alternatives considered

- **Parts named by strings.** A second name to keep in step with the types,
  and a wrong one is found at run time.
- **The order written by the game, checked by the engine.** It is what
  games do by hand; the arguments say it already.
- **A derive on one struct of all the values.** It would name parts by
  field, so two could share a type, but it hides the loaders behind
  attributes, and a check has no field.
- **Each part reloading on its own.** A game could then hold shops that sell
  an item its items no longer have.
- **Parts side by side on threads.** The web and the Playdate have none, and
  nothing has measured a load that needs them.
