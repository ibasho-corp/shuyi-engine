#!/usr/bin/env bash
# Runs each argument, a command line, at once, and prints each one's output whole when
# it ends, with how long it took. It fails when one failed, after all have ended.
# sound-parity.yml's recorders build with it (ticket 4222):
#
#   bash tools/sound-parity/side-by-side.sh "cargo build …" "python3 …"
#
# Two cargo commands in one profile's folder would only wait for each other.

set -uo pipefail
out=$(mktemp -d)
pids=()
for number in $(seq "$#"); do
  (
    start=$SECONDS
    bash -c "${!number}" > "$out/$number" 2>&1
    code=$?
    echo "$((SECONDS - start)) s, exit $code" > "$out/$number.took"
    exit "$code"
  ) &
  pids+=("$!")
done

failed=0
for number in $(seq "$#"); do
  wait "${pids[$((number - 1))]}" || failed=1
  echo "::group::${!number}: $(cat "$out/$number.took")"
  cat "$out/$number"
  echo "::endgroup::"
done
exit "$failed"
