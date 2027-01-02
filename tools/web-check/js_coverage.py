"""The web shell's JS coverage as lcov, from V8's precise coverage (ticket 3598).

`check.py` takes V8's block coverage of a page over Chromium's DevTools
protocol (`Profiler.takePreciseCoverage`, with `callCount` and `detailed`)
and hands each script's functions here with its source. V8 gives ranges
of the source, each with how many times it ran; the innermost range over a
character is that character's count. `line_hits` turns them into a count a
line, which lcov's `DA` lines hold and SonarCloud reads
(`sonar.javascript.lcov.reportPaths`).

V8's `startOffset` and `endOffset` count UTF-16 code units, as JS indexes
a string, not UTF-8 bytes and not Python's code points: a character past
U+FFFF is two of them. Lines end at `\\n`, `\\r\\n` or `\\r`, as an editor and
Sonar count them.

A line counts as code unless it is blank, only a comment, or only closing
or opening punctuation (`}`, `});`, `})();`): those have no statement of
their own, and V8 gives them the count of whichever range they close, which
is 0 after a `return`. A code line's count is the highest over its
characters, so `} else {` and `if (x) {` count when any part of them ran.

Node measures with the same V8: `js_coverage.py node <folder> <lcov>` merges
what a test run under `NODE_V8_COVERAGE=<folder>` ran of the shell's scripts
(`crates/cli/web`) into that lcov file (ticket 4825).

Standard library only, so `test_js_coverage.py` runs without Playwright.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from urllib.parse import unquote, urlsplit

# The characters a line of only punctuation is made of.
PUNCTUATION = set("{}()[];,")


def utf16_length(text: str) -> int:
    """`text`'s length in UTF-16 code units, as JS counts it."""
    return sum(2 if ord(ch) > 0xFFFF else 1 for ch in text)


def unit_counts(length: int, functions: list[dict]) -> list[int]:
    """The count of each UTF-16 unit of a script of `length` units.

    Every range of every function, outer before inner (by start, then the
    longer first), so the innermost range's count is the one that stays.
    """
    counts = [0] * length
    ranges = [r for function in functions for r in function["ranges"]]
    ranges.sort(key=lambda r: (r["startOffset"], -r["endOffset"]))
    for r in ranges:
        start = max(0, r["startOffset"])
        end = min(length, r["endOffset"])
        if start < end:
            counts[start:end] = [r["count"]] * (end - start)
    return counts


def lines(source: str) -> list[tuple[str, int]]:
    """Each line of `source` with the UTF-16 offset it starts at, without its end."""
    out = []
    offset = 0
    i = 0
    start = 0
    start_offset = 0
    while i < len(source):
        ch = source[i]
        if ch in "\r\n":
            out.append((source[start:i], start_offset))
            width = 2 if source.startswith("\r\n", i) else 1
            i += width
            offset += width
            start = i
            start_offset = offset
            continue
        offset += 2 if ord(ch) > 0xFFFF else 1
        i += 1
    if start < len(source):
        out.append((source[start:], start_offset))
    return out


def code_lines(source: str) -> list[bool]:
    """Whether each line of `source` (as `lines` splits it) is code.

    Blank lines, lines of only a comment (`//`, or inside `/* */`) and
    lines of only punctuation aren't.
    """
    out = []
    in_comment = False
    for text, _ in lines(source):
        rest = text.strip()
        code = ""
        while rest:
            if in_comment:
                end = rest.find("*/")
                if end < 0:
                    rest = ""
                else:
                    in_comment = False
                    rest = rest[end + 2 :].strip()
            elif rest.startswith("//"):
                rest = ""
            elif rest.startswith("/*"):
                in_comment = True
                rest = rest[2:]
            else:
                # A comment after code doesn't change that the line is code.
                code = rest
                rest = ""
                if "/*" in code and "*/" not in code[code.index("/*") :]:
                    in_comment = True
        out.append(bool(code) and not set(code) <= PUNCTUATION)
    return out


def spans(source: str, functions: list[dict]) -> bool:
    """Whether V8's record of a script (its `functions`) spans `source` whole.

    The script's own function, first, runs from 0 to the end of what V8
    ran: a record of another text, of another length, doesn't.
    """
    if not functions or not functions[0]["ranges"]:
        return False
    whole = functions[0]["ranges"][0]
    return whole["startOffset"] == 0 and whole["endOffset"] == utf16_length(source)


def line_hits(source: str, functions: list[dict]) -> dict[int, int]:
    """The count of each code line of `source`, by line number from 1."""
    counts = unit_counts(utf16_length(source), functions)
    hits = {}
    for number, ((text, offset), code) in enumerate(zip(lines(source), code_lines(source)), start=1):
        if not code:
            continue
        best = 0
        unit = offset
        for ch in text:
            if not ch.isspace():
                best = max(best, counts[unit])
            unit += 2 if ord(ch) > 0xFFFF else 1
        hits[number] = best
    return hits


Coverage = dict[str, dict[int, int]]
"""Line hits by file, the file named from the repository's root."""


def add(into: Coverage, path: str, hits: dict[int, int]) -> None:
    """Adds `hits` of `path` into `into`, summing the counts of a line."""
    lines_of = into.setdefault(path, {})
    for number, count in hits.items():
        lines_of[number] = lines_of.get(number, 0) + count


def read_lcov(text: str) -> Coverage:
    """The `SF` and `DA` records of an lcov file (the rest is left out)."""
    out: Coverage = {}
    path = None
    for line in text.splitlines():
        if line.startswith("SF:"):
            path = line[3:]
            out.setdefault(path, {})
        elif line.startswith("DA:") and path is not None:
            number, count = line[3:].split(",")[:2]
            add(out, path, {int(number): int(count)})
        elif line == "end_of_record":
            path = None
    return out


def write_lcov(coverage: Coverage) -> str:
    """`coverage` as lcov: per file `SF`, its `DA` lines, `LF`, `LH`."""
    out = ["TN:"]
    for path in sorted(coverage):
        hits = coverage[path]
        out.append(f"SF:{path}")
        out += [f"DA:{number},{hits[number]}" for number in sorted(hits)]
        out.append(f"LF:{len(hits)}")
        out.append(f"LH:{sum(1 for count in hits.values() if count > 0)}")
        out.append("end_of_record")
    return "".join(f"{line}\n" for line in out)


def merge_into(file: Path, coverage: Coverage) -> None:
    """Adds `coverage` to the lcov file `file`, which it makes if missing.

    The merge is written beside it and then moved over it in one step, so
    a run stopped while writing leaves the last whole file, never half of
    one.
    """
    merged: Coverage = {}
    if file.exists():
        merged = read_lcov(file.read_text(encoding="utf-8"))
    for path, hits in coverage.items():
        add(merged, path, hits)
    file.parent.mkdir(parents=True, exist_ok=True)
    partial = file.with_name(file.name + ".partial")
    partial.write_text(write_lcov(merged), encoding="utf-8", newline="\n")
    os.replace(partial, file)


# The shell's scripts, from the repository's root.
SHELL = Path("crates/cli/web")


def of_node(folder: Path, root: Path) -> Coverage:
    """What the records node left in `folder` ran of the shell's scripts in `root`.

    A script may be there more than once, as a test loads it in a context of
    its own each time: its counts are summed.
    """
    coverage: Coverage = {}
    names = {script.name: script for script in (root / SHELL).glob("*.js")}
    for record in sorted(folder.glob("coverage-*.json")):
        for script in json.loads(record.read_text(encoding="utf-8"))["result"]:
            path = unquote(urlsplit(script["url"]).path)
            file = names.get(path.rsplit("/", 1)[-1])
            if file is None or not path.endswith(f"/{SHELL.as_posix()}/{file.name}"):
                continue
            source = file.read_bytes().decode("utf-8")
            if spans(source, script["functions"]):
                add(coverage, f"{SHELL.as_posix()}/{file.name}", line_hits(source, script["functions"]))
    return coverage


def main(args: list[str]) -> int:
    """`node <folder> <lcov>`: fails when the run touched none of the shell's scripts."""
    if len(args) != 3 or args[0] != "node":
        print("usage: js_coverage.py node <NODE_V8_COVERAGE folder> <lcov file>", file=sys.stderr)
        return 2
    coverage = of_node(Path(args[1]), Path(__file__).resolve().parents[2])
    if not coverage:
        print(f"{args[1]}: no record of a script of {SHELL.as_posix()}", file=sys.stderr)
        return 1
    merge_into(Path(args[2]), coverage)
    print(f"coverage: {', '.join(sorted(coverage))} into {args[2]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
