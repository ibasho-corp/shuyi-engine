# ADR-0334: `changes` searches a game's code, data, scripts and workflows, at word boundaries

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 3728; 3456; 4926 (a `find` string over two lines)
- **Amends:** ADR-0171 §1 (which of the game's files are searched, and how a `find` string matches)
- **Governs:** `crates/cli/src/contract/changes.rs`,
  `crates/cli/src/contract/changes/`

## Context

ADR-0171 §1 searched a migration's `find` strings in the game's `*.rs`
and `Cargo.toml` files. A migration isn't limited to those: 3361's is a
line of a shell script, 2576's is text of a RON language file, and both
answered that the game had no call site, whatever it held. A plain
substring also named other items whose name ends the same way: `Plan {`
matched `AttackPlan {`.

## Decision

1. The files searched are every UTF-8 file of up to 1 MB below the
   game's root with the extension `rs`, `toml`, `ron`, `dlg`, `map`,
   `sh`, `ps1`, `yml`, `yaml`, `js` or `html`. `md`, `json` and `txt`
   stay out. Skipped: `target/`, folders whose name starts with `.`
   except `.cargo/` and `.github/`, and a folder below the root with its
   own `[workspace]`.
2. The sites in `*.rs` and `*.toml` files are listed before the others.
3. A `find` string matches at word boundaries: where its first or last
   character is `_`, a letter or a digit, the character beside that end
   of the match is none of these. An end that is punctuation matches
   beside anything. There is no parser.
4. The text answer of a migration with no `find` string says it wasn't
   searched, and one with none found names what was searched.

## Consequences

- An agent knows from the answer which migrations to search for by hand.
- A hit may be in a file the game generates or copies in (`js`, `html`,
  `yml`); the code hits come first, so it is read last.
- The same name for a different item of the game's still matches.
- A new kind of file that a migration changes needs its extension added.

## Alternatives considered

- **Every text file** — ledgers, tickets and lock-like files that quote
  engine names would bury the hits.
- **Matching by syntax (`syn`)** — reads only Rust, and weighs on every
  game's tools.
- **A `find` string required of every migration** — some changes have no
  string that marks them.
