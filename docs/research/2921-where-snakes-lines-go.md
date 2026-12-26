# Where Snake's lines go, and the number "few lines" means for it

Research for ticket 2921, measured **2026-11-28** on `main` at `2679b6a3`.
The end goal (`docs/decisions.md`, 2026-10-19) asks for a game made "in
under an hour and in few lines", and Snake is that goal's own game
(`evals/tasks/snake.ron`, its reference `examples/snake`). This page counts
every item of the reference, says which an author should have to write,
and names the engine change that takes each of the others.

**In short:**

- **937 code lines**, not 1,300. The outside review's 1,300 (and the 1,340
  the ticket checked) counted comments and blank lines.
  `template_lines::count`, the counter of `cargo xtask template-lines`
  (2512), counts 937 in `src/`, `build.rs` and `examples/tools.rs`, 2
  more in `#[cfg(test)]` items, 931 in `tests/`. The `blank` template the
  task starts from has 213.
- **313 of them are snake's**: its rules (`rules.rs`, 240), its looks
  and the data its scene shows. The other **624** are what any game, any
  real-time grid game or the tools write in the same shape.
- **The target: 410 code lines over the `arcade` base**, once 2787's part,
  3255 and the seven new tickets below land: snake's own 308 and 102 of
  glue. Over `blank`, without 2787's part, about 510. Today an author
  writes about 898 over `blank`.
- **Box-pushing** (the tutorial's last step, over `blank`): 971 today,
  about **926** once 3255 and 3274 land (3273, done, took it to 960;
  2298, done, took none:
  its `level.rs` reads one kind at a time), less what 3465 takes
  of its tools. **Tic-tac-toe** (over the grid template): no target; none
  of the groups is in its own lines (see *The other references*).

The data files (`files/*.ron`, `files/board.map`), written in the engine's
formats: **171 lines** in 9 files, by the same counter.

## The four labels

- **game**: snake's own rules or looks, which any engine leaves to the
  author.
- **real-time grid**: what any game on a grid in real time writes: 2787's
  part (the `arcade` base) or a kit item.
- **every game**: what any game writes in the same shape: an engine part,
  as 2511 did for the short path, or the `blank` base already.
- **tools**: what hands the game to the contract and the eval.

## The table

Every top-level item of `examples/snake`'s Rust outside tests, in file
order, with its code lines (the appendix's script, whose per-file sums
equal the counter's). **Taken by** is the change that takes the row:
**base** is the `blank` template's own file (2511), **2787** the arcade
part, and a number an engine ticket. **Left** is what the author still
writes over the `arcade` base once all of them land: an estimate, read
from the code, of the lines that stay the game's.

| File | Item | Lines | Label | Taken by | Left | Why |
| --- | --- | ---: | --- | --- | ---: | --- |
| `src/lib.rs` | `mod app_info` | 1 | every game | base | 0 |  |
| `src/lib.rs` | `mod rules`, `mod screens` | 2 | game | — | 2 |  |
| `src/lib.rs` | `mod tools` | 2 | tools | 3465 | 0 |  |
| `src/lib.rs` | `use` lines | 8 | every game | base | 4 | imports go with the code they serve |
| `src/lib.rs` | `FILES` | 1 | every game | base | 0 |  |
| `src/lib.rs` | `BOARD`, `TUNING` | 2 | game | — | 2 |  |
| `src/lib.rs` | `CONSOLE` | 1 | game | — | 1 | its screen's size |
| `src/lib.rs` | `Own` | 6 | game | — | 6 |  |
| `src/lib.rs` | `impl Own` | 13 | game | — | 13 | a seed per run is its own rule |
| `src/lib.rs` | `own` | 26 | every game | 2298, 3273 | 12 | two files of two kinds, every error at once |
| `src/lib.rs` | `Data` | 1 | every game | base | 0 |  |
| `src/lib.rs` | `game` | 10 | every game | base | 3 | the console, the background and the hook are its own lines |
| `src/lib.rs` | `ON_SYSTEM` | 5 | every game | 3275 | 0 | a pause menu on focus loss |
| `src/lib.rs` | `made` | 4 | every game | base | 0 |  |
| `src/main.rs` | `main` and its attribute | 5 | every game | base | 0 |  |
| `src/rules.rs` | `#![deny(clippy::float_arithmetic)]` | 1 | real-time grid | 2787 | 0 | the part's rules crate has it |
| `src/rules.rs` | `use` lines | 7 | game | — | 5 |  |
| `src/rules.rs` | `FLOOR`, `WALL` | 2 | game | — | 2 | its terrains |
| `src/rules.rs` | `TERRAIN_NAMES`, `terrain_named` | 5 | real-time grid | 3273 | 0 | every grid game writes them (the grid template, the tutorial) |
| `src/rules.rs` | `MAX_WIDTH`, `MAX_HEIGHT` | 2 | game | — | 2 |  |
| `src/rules.rs` | `Feature`, `impl MapFeature` | 5 | game | — | 5 | its map's one mark |
| `src/rules.rs` | `FORMAT`, `Board` | 2 | real-time grid | 2787 | 1 | the part has them; snake changes the size |
| `src/rules.rs` | `Tuning`, `impl AssetKind` | 12 | game | — | 12 |  |
| `src/rules.rs` | `id` | 8 | real-time grid | 2162 | 0 | the engine's `ActionIds::id` already does it |
| `src/rules.rs` | `turns_of` | 8 | real-time grid | 2787 | 0 | the part's hero is steered by the same four actions |
| `src/rules.rs` | `opposite` | 8 | real-time grid | 2162 | 0 | `Dir` has no way back |
| `src/rules.rs` | `Event` | 14 | game | — | 14 |  |
| `src/rules.rs` | `Outcome` | 9 | game | — | 9 |  |
| `src/rules.rs` | `MAX_TURNS` | 1 | game | — | 1 |  |
| `src/rules.rs` | `Snake` | 15 | game | — | 15 |  |
| `src/rules.rs` | `impl Snake` | 142 | game | — | 142 | the rules: moves, turns, growth, food, speed |
| `src/rules.rs` | `place_food` | 11 | game | — | 11 |  |
| `src/rules.rs` | `impl TickSim for Snake` | 20 | game | — | 17 | `hash` (3) is the part's |
| `src/screens.rs` | `use` lines | 12 | real-time grid | 2787 | 6 |  |
| `src/screens.rs` | `EAT`, `DIE` | 2 | game | — | 2 |  |
| `src/screens.rs` | `every` | 8 | every game | base, 3275 | 1 |  |
| `src/screens.rs` | `Title`, its `Screen` | 44 | every game | base, 3466 | 2 | the base's title, rewritten for 15 rows; `title.steer` is snake's |
| `src/screens.rs` | `AREA` | 1 | game | — | 1 |  |
| `src/screens.rs` | `TERRAIN_LOOKS`, `Terrain`, `impl Terrains` | 15 | real-time grid | 3273 | 4 | the table's two rows stay |
| `src/screens.rs` | `GLYPHS` | 5 | real-time grid | 2787 | 2 | its colours' names |
| `src/screens.rs` | `Part`, `impl Part` | 18 | game | — | 18 | its looks |
| `src/screens.rs` | `Piece`, `impl MapUnit` | 18 | real-time grid | 2787, 3274 | 4 |  |
| `src/screens.rs` | `Glyphs`, `impl UnitPainter` | 23 | real-time grid | 3274 | 0 | two glyphs in a colour, as the tutorial paints its pieces |
| `src/screens.rs` | `scene` | 24 | real-time grid | 2787 | 12 | the units are snake's |
| `src/screens.rs` | `Stage`, `impl Stage` | 23 | real-time grid | 2787 | 3 |  |
| `src/screens.rs` | `impl Screen for Stage` | 71 | real-time grid | 2787, 3255, 3275 | 26 | the score line (13), the sounds and the end (8), the menu's choice (5) |
| `src/screens.rs` | `Then` | 6 | every game | 3275 | 0 |  |
| `src/screens.rs` | `dialog` | 11 | every game | 3275 | 0 |  |
| `src/screens.rs` | `Pause`, `PAUSE_ITEMS`, its `Screen` | 57 | every game | 3275 | 0 |  |
| `src/screens.rs` | `Over`, `impl Over`, its `Screen` | 53 | every game | 3275 | 6 | which line says how it ended, and the score |
| `src/tools.rs` | `use` lines | 15 | tools | 3465 | 3 |  |
| `src/tools.rs` | `PATTERN_MAP` | 1 | tools | 3465 | 0 |  |
| `src/tools.rs` | `OPTIONS`, `seed_of` | 17 | tools | 3465 | 2 |  |
| `src/tools.rs` | `StageData`, `impl StageData` | 28 | game | — | 28 | what an agent asks of a run is the game's |
| `src/tools.rs` | `scene` | 7 | tools | 3465 | 3 |  |
| `src/tools.rs` | `events` | 4 | tools | 3465 | 0 |  |
| `src/tools.rs` | `session_of` | 7 | tools | 3465 | 0 |  |
| `src/tools.rs` | `lines` | 4 | tools | 3465 | 0 |  |
| `src/tools.rs` | `Tools`, `impl Tools` | 31 | tools | 3465 | 0 |  |
| `src/tools.rs` | `impl GameTools for Tools` | 57 | tools | 3465 | 8 | the builder and the replay's first state |
| `build.rs` | `main` | 8 | tools | base | 0 |  |
| `examples/tools.rs` | `use`, `main` | 8 | tools | base | 0 |  |
| | **Total** | **937** | | | **410** | |

By label:

| Label | Lines | Left |
| --- | ---: | ---: |
| game | 313 | 308 |
| real-time grid | 223 | 58 |
| every game | 240 | 28 |
| tools | 161 | 16 |
| **Total** | **937** | **410** |

A **game** row keeps its lines but for 5: the imports that go with the
code taken away (2) and `TickSim::hash` (3), which the part's rules have.

## What takes each group

Searched with `grep -rnw '<name>' tickets/open` for each type and function
below, and in the engine's crates for what already does it.

### Real-time grid (223 lines, 58 left)

- **The arcade part, 2787** (open): its stage is a `TickSim` stepped by
  `TickDriver`, drawn through `MapScene` and the glyph skin, with its tools
  and its replay. Over the `arcade` base the author edits its stage
  instead of writing one. 2787 takes these rows: the rules crate's
  `#![deny(clippy::float_arithmetic)]`, `FORMAT` and `Board`, `turns_of`
  (its hero is steered by the same four actions), `GLYPHS`, `Piece` with
  its `MapUnit`, `scene`, `Stage` with `impl Stage`, and the frame of
  `impl Screen for Stage` (its name, actions, the driver's loop,
  `state_hash`, `covered`). What stays is snake's: its units in `scene`, its
  score line, its sounds. 2787 checks its part against these rows (its
  **From 2921** line).
- **3273** (new): the terrain table. `TERRAIN_NAMES`, `terrain_named`,
  `TERRAIN_LOOKS`, `Terrain` and `impl Terrains` are written alike by
  snake, the grid template's stage and the tutorial's `level.rs` and
  `board.rs`: one `TerrainTable` const that is both the `.map` legend's
  lookup and the glyph skin's `Terrains`.
- **3274** (new): the glyph skin paints units by their look. `Glyphs` and
  its `UnitPainter` (23) are the tutorial's `Pieces` (29) again: two
  glyphs in a palette colour on the unit's tile. A unit that says its look
  is painted by the engine's painter.
- **2162** (new): `Dir::opposite` in the core, and snake's `id` replaced by
  the engine's `ActionIds::id` (`crates/ui/src/tick.rs`), which does the
  same already.
- **3255** (open): every screen is found on the stack, so `as_any` and
  `as_any_mut` (6 lines of `impl Screen for Stage`) go.

### Every game (240 lines, 28 left)

- **The base** (2511, done): `mod app_info`, `FILES`, `Data`, `game`,
  `made`, `main` and most of `lib.rs`'s imports are the `blank` template's
  own, which snake kept in its shape. The 3 left in `game` are snake's
  console, background and system hook.
- **3275** (new): a ready-made pause menu and a run's end. `Pause`,
  `PAUSE_ITEMS`, `dialog`, `Then` and `Over` (127 lines) are the two
  overlays most small games write: Resume or back to the title; how the
  run ended, Again or the title. With them, `ON_SYSTEM` (the pause menu on
  focus loss) is the engine's too. Snake keeps which line says how its run
  ended and its score (6).
- **3466** (new): the `blank` title lays its rows out by the console's
  height. Snake rewrote the base's `title.rs` (44 lines) because its rows
  8–15 don't fit a console 15 rows tall; with rows from the height it
  keeps the base's and adds its one line on steering (2).
- **2298** (new): several files of different kinds read at once, every
  file's errors together. `own` (26) registers two formats, loads two
  files and collects their errors by hand, as the tutorial's `level.rs`
  does; with 2298 and 3273's lookup it is about 12.

### Tools (161 lines, 16 left)

- **The base**: `build.rs` and `examples/tools.rs` are the `blank`
  template's.
- **3465** (new): `BasicTools` takes a stage's scene, events, seed and tick
  replay, and reads the one-bit pattern map by its file's name, so a game
  on the short path with a stage writes no `GameTools`. Snake's `Tools`,
  `impl GameTools`, `session_of`, `seed_of`, `OPTIONS`, `events`, `lines`
  and `PATTERN_MAP` (145 lines with their imports) become a builder of
  about 16.
  `StageData` stays: what the scene's data holds is the game's (the task
  asks for `length`, `score` and `over`), so its row is **game**. 2558
  (open) gives `BasicTools` a game's formats for `import`, beside the
  builder 3465 (done) gave it.

## The target

Over the `arcade` base, once 2787, 3255 and the seven new tickets land:

```text
game            313 −   5  (2787: 2 imports, hash 3)              = 308
real-time grid  223 − 165  (2787 98, 3274 27, 3273 16, 2162 16,
                            3255 6, 3275 2)                       =  58
every game      240 − 212  (3275 129, 3466 42, base 27,
                            2298 and 3273 14)                     =  28
tools           161 − 145  (3465 129, base 16)                    =  16
                                                                   ----
                                                                    410
```

The shares of a row two tickets take are estimates, the sums are the
table's. **410 code lines over the `arcade` base** is what "few lines"
means for snake: its own 308, and 102 the engine can't take without taking
snake's choices (its score line, its sounds, what its scene says).

Without 2787's part, over `blank`: the rows 2787 takes are the author's
again, 101 lines (the stage's frame 37, `Stage` 20, `scene` 12, `Piece`
10, the rest 19, and `hash` 3), so **410 + 101 = about 510**. Today, with none of it: 937
less the 39 lines snake keeps as `blank` writes them (`main` 5, `build.rs`
8, `examples/tools.rs` 8, `made` 4, `game` 7, imports 4, `FILES`, `Data`
and `mod app_info` 3) is **about 898**.

## The other references

- **Box-pushing** (`site/tutorial/10-ship`, over `blank`): 971 code lines
  (`board.rs` 210, `title.rs` 70, `tools.rs` 161, `rules.rs` 142,
  `levels.rs` 101, `action.rs` 60, `level.rs` 57, `lib.rs` 39, the rest
  131). The groups that apply: 3273 (its terrain names, looks and
  `Terrains`, 21 lines, about 5 left: −16), 3274 (`Pieces`, 29 lines, its
  looks' `match` of 6 left: −23) and 3255 (two screens' `as_any`, −6).
  2298, done, took none of `formats` and `read`: `read` loads one level
  and `read_all` one kind, so its `load_all` doesn't fit. **971 − 45 =
  about 926.** 3465 takes some of its `impl GameTools` (71 lines) too, but
  a turn game with a bot and `playtest` keeps more of its tools than a
  tick game: not counted until 3465 says how much.
- **Tic-tac-toe** (`evals/references/tic-tac-toe`, over the grid
  template): 562 code lines in the three files it replaces (its stage 199,
  its tools 199, its rules 164). **No target:** the rows these groups
  take are in its base, unchanged (`seed_of`, `session_of`, `as_any` are
  the grid part's), so the tickets shorten the grid template, not its lines
  over it. Its own lines are its rules, its board's look and its bot.

## Appendix: the counting script

Counts as `template_lines::count` does (a line counts when its code
outside comments isn't blank, or it is a non-blank line inside a string;
`#[cfg(test)]` items count as tests; a generated file is left out), per
top-level item, and fails when a file's sum isn't the counter's. Run from
the repository's root, with the file saved as `items.py` anywhere:

```text
python items.py examples/snake src build.rs examples/tools.rs
python items.py site/tutorial/10-ship crates
python items.py evals/references/tic-tac-toe crates
```

```python
"""Ticket 2921: a game's code lines per top-level item.

Counts as `template_lines::count` does (crates/xtask/src/template_lines.rs):
a Rust line counts when its code outside comments isn't blank, or when it
is a non-blank line inside a string; lines of `#[cfg(test)]` items count as
tests. Then checks each file's sum against `cargo xtask template-lines
<folder> --json`, so a drift between this copy and the counter fails.

    python docs/research/2921-items.py examples/snake src build.rs examples/tools.rs
"""

import json
import re
import subprocess
import sys
from pathlib import Path


def lex(text):
    """Per line: (code outside comments and strings, in a string)."""
    out = []
    code, in_str = [], False
    i, n = 0, len(text)
    state = None  # None, 'block' (depth), 'str', 'raw' (hashes)
    depth = 0
    hashes = 0
    line_in_str = False
    while i < n:
        c = text[i]
        if c == "\n":
            out.append(("".join(code), line_in_str))
            code = []
            line_in_str = state in ("str", "raw")
            i += 1
            continue
        if state == "block":
            if text.startswith("/*", i):
                depth += 1
                i += 2
            elif text.startswith("*/", i):
                depth -= 1
                i += 2
                if depth == 0:
                    state = None
            else:
                i += 1
            continue
        if state == "str":
            code.append("s")
            if c == "\\":
                i += 2
            elif c == '"':
                state = None
                i += 1
            else:
                i += 1
            continue
        if state == "raw":
            code.append("s")
            if c == '"' and text[i + 1 : i + 1 + hashes] == "#" * hashes:
                state = None
                i += 1 + hashes
            else:
                i += 1
            continue
        if text.startswith("//", i):
            while i < n and text[i] != "\n":
                i += 1
            continue
        if text.startswith("/*", i):
            state, depth = "block", 1
            i += 2
            continue
        m = re.match(r'b?r(#*)"', text[i:])
        if m and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            hashes = len(m.group(1))
            state = "raw"
            code.append("s")
            i += len(m.group(0))
            continue
        if c == '"':
            state = "str"
            code.append("s")
            i += 1
            continue
        if c == "'":
            m = re.match(r"'(\\[^']+|[^'\\\n])'", text[i:])
            if m:
                code.append("c")
                i += len(m.group(0))
                continue
        code.append(c)
        i += 1
    out.append(("".join(code), line_in_str))
    return out


def counted(text):
    """Per line: whether it counts, and its code."""
    raw = text.split("\n")
    lines = lex(text)
    result = []
    for k, (code, in_str) in enumerate(lines):
        s = in_str and raw[k].strip() != ""
        result.append((s or code.strip() != "", code))
    return result


ITEM = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+fn|fn|struct|enum|const|static|type|mod|trait|use|impl(?:<[^>]*>)?)\b\s*(.*)"
)


def items(text):
    """Top-level items: (name, code lines, test lines)."""
    lines = counted(text)
    found = []
    depth, start, test, name = 0, None, False, None
    pending_test = False
    for k, (counts, code) in enumerate(lines):
        stripped = code.strip()
        if depth == 0 and start is None:
            if not counts:
                continue
            if stripped.startswith("#![") or stripped.startswith("//!"):
                found.append(["(inner attribute)", 1, 0])
                continue
            start, test, name = k, pending_test, None
        if stripped.startswith("#[cfg(test)]") and depth == 0:
            test = True
        if name is None:
            m = ITEM.match(code)
            if m:
                name = re.sub(r"\s+", " ", stripped).rstrip("{;= ").strip()
        depth += code.count("{") + code.count("(") + code.count("[")
        depth -= code.count("}") + code.count(")") + code.count("]")
        if depth == 0 and start is not None and (stripped.endswith("}") or stripped.endswith(";")):
            n = sum(1 for c, _ in lines[start : k + 1] if c)
            label = name or lines[start][1].strip()
            if label.startswith("use ") or label.startswith("pub use "):
                label = "use"
            if found and label == "use" and found[-1][0] == "use":
                found[-1][1] += n
            else:
                found.append([label, 0 if test else n, n if test else 0])
            start = None
    return found


def main():
    folder = Path(sys.argv[1])
    paths = []
    for p in sys.argv[2:]:
        q = folder / p
        paths += sorted(q.rglob("*.rs")) if q.is_dir() else [q]
    paths = [p for p in paths if p.name != "tests.rs" and "tests" not in p.relative_to(folder).parts]
    ran = subprocess.run(
        ["cargo", "xtask", "template-lines", str(folder), "--json"],
        capture_output=True, text=True, check=True,
    )
    files = {f["path"]: f for f in json.loads(ran.stdout.splitlines()[0])[0]["files"]}
    total, ok = 0, True
    for p in paths:
        rel = p.relative_to(folder).as_posix()
        text = p.read_text(encoding="utf-8")
        first = text.split("\n", 1)[0]
        if "Generated by" in first and "Do not edit" in first:
            continue  # the counter leaves generated files out
        rows = items(text)
        code = sum(r[1] for r in rows)
        want = files.get(rel, {}).get("lines", 0)
        flag = "" if code == want else f"  MISMATCH: the counter says {want}"
        ok &= code == want
        print(f"## {rel}: {code}{flag}")
        for label, n, t in rows:
            extra = f" (+{t} test)" if t else ""
            print(f"{n:5}  {label[:90]}{extra}")
        total += code
    print(f"total: {total}")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
```
