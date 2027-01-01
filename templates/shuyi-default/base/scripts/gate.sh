#!/usr/bin/env bash
# Runs one gate of .github/workflows/ci.yml: `bash scripts/gate.sh <command>`.
#
# The workflow's log is public, and a gate that fails prints what it found: a
# value, a line of text, a frame. So with the private files checked out
# (private/files/), nothing the gate prints reaches the log, and a failure
# names only what failed: a test, a scenario, a file and its line, a problem
# code (the engine's ADR-0282). To see the rest, run the gate on your own
# machine with the private files (`cargo shuyi private-assets`). Without
# them, the gate runs as it is.
set -euo pipefail

if [ ! -d private/files ]; then
  exec "$@"
fi

# What the gate printed is kept outside the game, and deleted with the step.
kept=$(mktemp -d)
trap 'rm -rf "$kept"' EXIT
gate="${1:-} ${2:-} ${3:-}"
# `shuyi`'s operations answer JSON, which names apart from what it quotes.
json=""
case "$gate" in
  "cargo shuyi check-keys") ;;
  "cargo shuyi "*) json=--json ;;
esac
status=0
# shellcheck disable=SC2086 # $json is one word, or none
"$@" $json > "$kept/out" 2> "$kept/err" || status=$?
# ci.yml sets CARGO_TERM_COLOR=always, which colors the words picked below.
# macOS's sed knows neither `\x1b` nor a bare `-i`, so neither is used.
esc=$(printf '\033')
for stream in out err; do
  sed "s/$esc\[[0-9;]*m//g" "$kept/$stream" > "$kept/plain"
  mv "$kept/plain" "$kept/$stream"
done
if [ "$status" = 0 ]; then
  echo "passed (its output is withheld: the private files are checked out)"
  exit 0
fi

echo "::error::$* failed. Its output is withheld, as it may quote the private files: run it on your machine with them."
case "$gate" in
  "cargo test "*)
    # A test's name and its binary are the code's, which is public; what a
    # failed test printed is not.
    sed -nE 's/^test ([A-Za-z0-9_:]+)( - should panic)? \.\.\. FAILED$/  test failed: \1/p' "$kept/out"
    sed -nE 's/^error: test failed, to rerun pass `([A-Za-z0-9_ -]+)`$/  in: cargo test \1/p' "$kept/err"
    sed -nE 's/^error: could not compile `([A-Za-z0-9_-]+)` \(([A-Za-z0-9_" -]+)\).*/  not built: \1 (\2)/p' "$kept/err"
    ;;
  "cargo shuyi check-keys")
    sed -nE 's/^  ([A-Za-z0-9_./-]+:[0-9]+):.*/  a hard-coded key at \1/p' "$kept/err"
    ;;
  "cargo shuyi "*)
    # Names, places and codes only: never a `message`, a value or a frame.
    sed -n '/^{/,$p' "$kept/out" | jq -r '
      def place: .file + (if .line then ":\(.line)" else "" end);
      (.code // empty | "  problem \(.): `cargo shuyi explain \(.)`"),
      (.result.scenarios[]? | select(.passed | not) | "  scenario failed: \(.name)"),
      (.result.errors[]? | "  \(.code // "error") in \(place)"),
      (.result.findings[]? | "  \(.code) in \(place)"),
      (.result.targets[]? | .target as $target | .problems[]? | select(.level == "error")
        | "  target \($target): \(.check) of \(.setting)")
    ' || echo "  its answer couldn't be read"
    ;;
esac
exit "$status"
