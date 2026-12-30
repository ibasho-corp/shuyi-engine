#!/usr/bin/env python3
"""The outcome cache of the mutants workflow (.github/workflows/mutants.yml,
ticket 3547): which of a pull request's mutants an earlier push already
caught, or found unviable.

A mutant's key names no line number of its file, so a mutant caught before is
still known when lines above it moved. It hashes the package, the file, the
function's name, the mutation (genre, replacement and the text replaced), the
function's own text, and where in that text the mutation is. A change to the
function brings its mutants back. A mutant outside any function takes the
file's non-blank lines as its text.

  plan --mutants LIST.json --cache DIR --out DIR
      Reads `cargo mutants --list --json` of the diff. Writes, in --out:
      `previously_caught.txt` (the names of the cached ones, as this tree
      has them, for `cargo mutants --iterate`), `left.txt` (the names to
      try) and `keys.tsv` (name, key). Prints `left=N` and `packages=a b`.
  save --cache DIR --keys keys.tsv --outcomes DIR
      Adds to the cache's `caught.txt` the keys of the names the outcome
      lists under --outcomes call caught or unviable. Prints `count=N`.
"""

import argparse
import hashlib
import json
import pathlib

CACHED = "caught.txt"
OUTCOMES = ("caught.txt", "unviable.txt", "previously_caught.txt")


def read_lines(path):
    """A file's lines without their ends, or none if it doesn't exist."""
    if not path.is_file():
        return []
    return path.read_text(encoding="utf-8").splitlines()


def write_lines(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(f"{line}\n" for line in lines), encoding="utf-8", newline="\n")


def replaced(lines, span):
    """The text a span covers: lines and columns from 1, the end excluded."""
    start, end = span["start"], span["end"]
    covered = lines[start["line"] - 1 : end["line"]]
    if not covered:
        return ""
    covered[-1] = covered[-1][: end["column"] - 1]
    covered[0] = covered[0][start["column"] - 1 :]
    return "\n".join(covered)


def describe(mutant, lines):
    """What a mutant's key hashes: everything but its file's line numbers."""
    span = mutant["span"]
    line = span["start"]["line"]
    function = mutant.get("function")
    if function:
        first = function["span"]["start"]["line"]
        name = function["function_name"]
        text = lines[first - 1 : function["span"]["end"]["line"]]
        within = line - first
    else:
        name = None
        text = [each for each in lines if each.strip()]
        within = sum(1 for each in lines[: line - 1] if each.strip())
    return [
        mutant["package"],
        mutant["file"],
        name,
        mutant["genre"],
        mutant["replacement"],
        replaced(lines, span),
        text,
        within,
        span["start"]["column"],
    ]


def keys_of(mutants, root):
    """Each mutant's name and key. Two that hash alike (two functions of one
    name and body in one file) are told apart by their order."""
    files = {}
    seen = {}
    keys = []
    for mutant in mutants:
        file = mutant["file"]
        if file not in files:
            files[file] = (root / file).read_text(encoding="utf-8").splitlines()
        what = json.dumps(describe(mutant, files[file]))
        nth = seen.get(what, 0)
        seen[what] = nth + 1
        digest = hashlib.sha256(f"{nth} {what}".encode("utf-8")).hexdigest()
        keys.append((mutant["name"], digest))
    return keys


def plan(args):
    mutants = json.loads(args.mutants.read_text(encoding="utf-8") or "[]")
    cached = set(read_lines(args.cache / CACHED))
    keys = keys_of(mutants, args.root)
    caught = [name for name, key in keys if key in cached]
    left = [name for name, key in keys if key not in cached]
    packages = sorted({m["package"] for m, (_, key) in zip(mutants, keys) if key not in cached})
    write_lines(args.out / "previously_caught.txt", caught)
    write_lines(args.out / "left.txt", left)
    write_lines(args.out / "keys.tsv", [f"{name}\t{key}" for name, key in keys])
    print(f"left={len(left)}")
    print(f"packages={' '.join(packages)}")


def save(args):
    keys = dict(line.rsplit("\t", 1) for line in read_lines(args.keys))
    cached = set(read_lines(args.cache / CACHED))
    for list_file in args.outcomes.rglob("*.txt"):
        if list_file.name in OUTCOMES:
            cached.update(keys[name] for name in read_lines(list_file) if name in keys)
    write_lines(args.cache / CACHED, sorted(cached))
    print(f"count={len(cached)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True)
    planning = commands.add_parser("plan")
    planning.add_argument("--mutants", type=pathlib.Path, required=True)
    planning.add_argument("--cache", type=pathlib.Path, required=True)
    planning.add_argument("--out", type=pathlib.Path, required=True)
    planning.add_argument("--root", type=pathlib.Path, default=pathlib.Path("."))
    planning.set_defaults(run=plan)
    saving = commands.add_parser("save")
    saving.add_argument("--cache", type=pathlib.Path, required=True)
    saving.add_argument("--keys", type=pathlib.Path, required=True)
    saving.add_argument("--outcomes", type=pathlib.Path, required=True)
    saving.set_defaults(run=save)
    args = parser.parse_args()
    args.run(args)


if __name__ == "__main__":
    main()
