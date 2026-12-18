#!/usr/bin/env bash
# A flake's second sighting, found (ticket 3958): reads CI's runs of the last
# DAYS days whose last attempt passed and whose first failed, writes each first
# attempt's failures with scripts/flaky-failures.sh, and runs `cargo xtask
# flaky sightings`, which lists each cell seen in two runs or more that
# tools/flaky.ron doesn't. With APPLY=true it keeps one open issue labelled
# `flaky` with that list, and closes it when the list is empty; otherwise it
# says what it would do (the PR's dry run).
#
#   APPLY=true|false bash scripts/flaky-sightings.sh <out dir>
#
# Needs `gh` with `actions: read` (and `issues: write` with APPLY=true) on
# GITHUB_REPOSITORY, and `jq`. The runs' logs are data: nothing here runs them.
set -euo pipefail

out=$1
days=${DAYS:-14}
apply=${APPLY:-false}
repo=${GITHUB_REPOSITORY:?}
mkdir -p "$out/runs"

# A day at a time: the runs API gives at most 1,000 runs a query.
for n in $(seq 0 $((days - 1))); do
  day=$(date -u -d "$n days ago" +%Y-%m-%d)
  gh api "repos/$repo/actions/workflows/ci.yml/runs?created=$day&status=success&per_page=100" --paginate \
    --jq '.workflow_runs[] | select(.run_attempt > 1) | .id'
done | sort -u > "$out/passed-on-a-re-run.txt"

while IFS= read -r run; do
  first=$(gh api "repos/$repo/actions/runs/$run/attempts/1" --jq .conclusion)
  if [ "$first" = failure ]; then
    echo "run $run: its first attempt failed"
    bash scripts/flaky-failures.sh "$run" 1 "$out/runs/$run"
  fi
done < "$out/passed-on-a-re-run.txt"

status=0
cargo xtask flaky sightings --runs "$out/runs" --days "$days" --repo "$repo" \
  --summary "$out/summary.md" || status=$?
# No summary is a run that broke, not a finding.
[ -f "$out/summary.md" ] || exit "$status"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
  cat "$out/summary.md" >> "$GITHUB_STEP_SUMMARY"
fi

title="Flakes seen twice, not in the ledger"
issue=$(gh issue list --repo "$repo" --label flaky --state open --json number --jq '.[0].number // empty')
if [ "$status" -ne 0 ]; then
  if [ "$apply" != true ]; then
    echo "dry run: would write $out/summary.md to ${issue:+issue #}${issue:-a new issue labelled flaky}"
  elif [ -n "$issue" ]; then
    gh issue edit "$issue" --repo "$repo" --body-file "$out/summary.md"
  else
    gh label create flaky --repo "$repo" --force --color d93f0b \
      --description "CI flakes seen twice and not in tools/flaky.ron"
    gh issue create --repo "$repo" --title "$title" --label flaky --body-file "$out/summary.md"
  fi
elif [ -n "$issue" ]; then
  comment="No cell outside tools/flaky.ron failed in two of CI's runs of the last $days days: closing."
  if [ "$apply" != true ]; then
    echo "dry run: would close issue #$issue"
  else
    gh issue close "$issue" --repo "$repo" --comment "$comment"
  fi
else
  echo "Nothing seen twice outside the ledger, and no issue open."
fi
