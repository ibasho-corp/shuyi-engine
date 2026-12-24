#!/usr/bin/env python3
"""Whether a change to `Cargo.lock` can change the sound (ticket 3908).

`lock_closure.py <base> <head>` reads the lock at both commits, walks each
from the sound's crates (`ROOTS`) through every dependency, and prints `true`
when a package of either walk was added, removed, or has another version,
source or checksum, `false` otherwise. `scripts/ci-changes.sh` runs it.

A root the head's lock doesn't have is an error, never `false`: a renamed or
dropped crate must be renamed or dropped here too. One that only the base
lacks is new, and new is `true`.
"""

from __future__ import annotations

import subprocess
import sys
import tomllib

# The sound's own crates, and the window whose loop and web loader carry it.
ROOTS = ("shuyi-sound", "shuyi-sound-out", "macroquad", "miniquad")

Package = tuple[str, str, str, str]


def closure(lock: str) -> tuple[set[Package], list[str]]:
    """The packages reached from `ROOTS`, and the roots the lock lacks."""
    by_name: dict[str, list[dict]] = {}
    for package in tomllib.loads(lock).get("package", []):
        by_name.setdefault(package["name"], []).append(package)

    def named(dependency: str) -> list[dict]:
        # `name`, `name version` or `name version (source)`: the lock says as
        # much as it needs to tell two packages of one name apart.
        name, _, rest = dependency.partition(" ")
        version, _, source = rest.partition(" ")
        found = [
            p
            for p in by_name.get(name, [])
            if version in ("", p["version"]) and source in ("", f"({p.get('source', '')})")
        ]
        if not found:
            raise ValueError(f"Cargo.lock has no package for the dependency `{dependency}`")
        return found

    missing = [root for root in ROOTS if root not in by_name]
    waiting = [p for root in ROOTS for p in by_name.get(root, [])]
    reached: set[Package] = set()
    while waiting:
        package = waiting.pop()
        key = (
            package["name"],
            package["version"],
            package.get("source", ""),
            package.get("checksum", ""),
        )
        if key in reached:
            continue
        reached.add(key)
        for dependency in package.get("dependencies", []):
            waiting.extend(named(dependency))
    return reached, missing


def changed(base: str, head: str) -> bool:
    """Whether the sound's packages differ between the two locks' texts."""
    after, missing = closure(head)
    if missing:
        raise ValueError(
            f"Cargo.lock has no package {', '.join(missing)}: "
            "change ROOTS in tools/sound-parity/lock_closure.py with it"
        )
    before, new = closure(base)
    return bool(new) or before != after


def lock_at(commit: str) -> str:
    return subprocess.run(
        ["git", "show", f"{commit}:Cargo.lock"],
        check=True,
        stdout=subprocess.PIPE,
        encoding="utf-8",
    ).stdout


def main(args: list[str]) -> int:
    if len(args) != 2:
        print("usage: lock_closure.py <base> <head>", file=sys.stderr)
        return 2
    try:
        answer = changed(lock_at(args[0]), lock_at(args[1]))
    except (ValueError, KeyError, subprocess.CalledProcessError) as error:
        print(f"::error::lock_closure.py: {error}", file=sys.stderr)
        return 1
    print("true" if answer else "false")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
