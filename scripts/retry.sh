#!/usr/bin/env bash
# Runs a command until it passes, waiting longer each time it fails: 15,
# 30, then 60 seconds, 405 seconds in all over nine tries, so a download
# outlasts a runner that loses its network for a few minutes (ticket 4235).
# For a download whose tool has no retry that waits that long: Playwright's
# downloader tries a browser five times with no wait between
# (`server/registry/browserFetcher.ts`).
#
# Usage:
#   bash scripts/retry.sh <command> [arguments...]
#
# The engine's `cargo xtask check-workflows` (rule 9) passes a download run
# under this script, and fails this script if its waits add up to less
# than six minutes.

set -uo pipefail

if [ "$#" -eq 0 ]; then
  echo "usage: bash scripts/retry.sh <command> [arguments...]" >&2
  exit 2
fi

waits=(15 30 60 60 60 60 60 60)
try=1
until "$@"; do
  if [ "$try" -gt "${#waits[@]}" ]; then
    echo "::error::$* failed $try times over $((15 + 30 + 60 * 6)) seconds" >&2
    exit 1
  fi
  wait=${waits[$((try - 1))]}
  echo "::warning::$* failed (try $try); trying again in $wait seconds" >&2
  sleep "$wait"
  try=$((try + 1))
done
