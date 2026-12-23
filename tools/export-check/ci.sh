#!/usr/bin/env bash
# The engine's checks of a package `export.yml` built (ticket 3050), which
# CI's `export` job hands it as its `check` script, run from the
# repository's root: check.sh on the package (ticket 3004), then the same
# input gives the same exposure report (ticket 3081): every hash in it, the
# program's and the archive's too. In between, a desktop package is started
# with no window (`shuyi try-package`, ticket 4808). Then recipient.sh: two recipients' copies of
# the package, and the detector over them and over it (ticket 3302). Then
# identity.sh: the fixture game's identity in its desktop package (ticket
# 3049).
#
# Usage: bash tools/export-check/ci.sh <target> <game folder>

set -euo pipefail

target=$1
game=$2
out="$game/dist/export/$target"
here=$(cd "$(dirname "$0")" && pwd)

bash "$here/check.sh" "$target" "$out"

# The package started as players get it, with no window and, on Linux, no
# display (ticket 4808): its report names the version and the pack.
case "$target" in
  windows|linux|macos)
    package="$out/$(sed -n 's/^  "package": "\(.*\)",\{0,1\}\r\{0,1\}$/\1/p' "$out/export-report.json" | head -n 1)"
    tried=$(env -u DISPLAY -u WAYLAND_DISPLAY cargo shuyi try-package "$package" | tr -d '\r') || failed=1
    printf '%s\n' "$tried"
    [ -z "${failed:-}" ] || { echo "ci: $package didn't start"; exit 1; }
    for line in 'result: passed' 'pack: hello-grid.pack, stamp ' 'version: [0-9]' 'screen: [a-z]'; do
      printf '%s\n' "$tried" | grep -q "^$line" || { echo "ci: the report has no \"$line\""; exit 1; }
    done
    ;;
esac

first="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/exposure-report.json"
cp "$out/exposure-report.json" "$first"
(cd "$game" && cargo shuyi export "$target" --release)
diff "$first" "$out/exposure-report.json"

bash "$here/recipient.sh" "$target" "$game"

bash "$here/identity.sh" "$target"

# TEMPORARY (ticket 4808's evidence, removed before the merge): a new game
# from the template, exported and started the same way.
case "$target" in
  windows|linux|macos)
    root=$(pwd)
    parent="${RUNNER_TEMP:-${TMPDIR:-/tmp}}/new-game"
    mkdir -p "$parent"
    (cd "$parent" && cargo run -q --manifest-path "$root/Cargo.toml" -p shuyi-cli -- new demo --template grid --engine-path "$root" --no-input)
    (cd "$parent/demo" && cargo run -q --manifest-path "$root/Cargo.toml" -p shuyi-cli -- export "$target" --release)
    made=$(sed -n 's/^  "package": "\(.*\)",\{0,1\}\r\{0,1\}$/\1/p' "$parent/demo/dist/export/$target/export-report.json" | head -n 1)
    env -u DISPLAY -u WAYLAND_DISPLAY cargo shuyi try-package "$parent/demo/dist/export/$target/$made"
    ;;
esac
