#!/usr/bin/env bash
# Whether a pull request's CI run must re-run a job because the job read a
# title the pull request no longer has (ticket 3927, ADR-0208). ci.yml's
# `tickets` and `api` jobs read the title as it is when they run
# (`scripts/pr-title.sh`) and record it with a `pr-title` annotation; a
# retitle starts no CI run, so this re-runs the jobs whose record is stale.
#
# Reads RUN_ID (a CI run's id), or HEAD_SHA (the head commit's latest CI run),
# PR_NUMBER if known, GH_REPO or GITHUB_REPOSITORY, GH_TOKEN, and DRY_RUN (1:
# decide, act on nothing). Prints the decision alone on standard output, and
# exits 0:
#   wait      the run is still going: its completion decides;
#   none      nothing to re-run;
#   failed    a stale job failed: the run's failed jobs are re-run;
#   job:<id>  a stale job passed: it is re-run, with the jobs that need it.
# Notices go to standard error. Needs `gh` and `jq`.
set -uo pipefail

repo=${GH_REPO:-${GITHUB_REPOSITORY:-}}
note() { printf '%s\n' "$*" >&2; }
decide() {
  printf '%s\n' "$1"
  exit 0
}
# `fetch <var> <path> [gh args]`: GitHub's answer for repos/<repo>/<path>.
# One that fails ends with `none`: a decision is never made on half the facts.
fetch() {
  local into=$1 path=$2 out
  shift 2
  if ! out=$(gh api "repos/$repo/$path" "$@"); then
    note "::warning::Could not read $path from GitHub; if the pull request's title changed, re-run CI's ticket checks by hand."
    decide none
  fi
  printf -v "$into" '%s' "$out"
}
rerun() {
  [ "${DRY_RUN:-0}" = 1 ] && return
  gh run rerun "$RUN_ID" "$@" --repo "$repo" ||
    note "::warning::Could not re-run CI run $RUN_ID ($*); re-run it by hand."
}

if [ -z "$repo" ]; then
  note "::error::Neither GH_REPO nor GITHUB_REPOSITORY is set."
  exit 2
fi
if [ -z "${RUN_ID:-}" ]; then
  if [ -z "${HEAD_SHA:-}" ]; then
    note "::error::Neither RUN_ID nor HEAD_SHA is set."
    exit 2
  fi
  # The head's latest run of this pull request: two pull requests can share a
  # head commit, and one's title never decides for the other's run.
  fetch runs "actions/workflows/ci.yml/runs?head_sha=$HEAD_SHA&event=pull_request&per_page=100" --paginate
  RUN_ID=$(jq -rs --arg pr "${PR_NUMBER:-}" '[.[].workflow_runs[]
    | select($pr == "" or any(.pull_requests[]; .number == ($pr | tonumber)))][0].id // empty' <<<"$runs")
  if [ -z "$RUN_ID" ]; then
    note "No CI run for $HEAD_SHA yet: it will read the title as it is."
    decide none
  fi
fi

fetch run "actions/runs/$RUN_ID"
status=$(jq -r .status <<<"$run")
if [ "$status" != completed ]; then
  note "CI run $RUN_ID is $status: its completion decides."
  decide wait
fi
event=$(jq -r .event <<<"$run")
# PR_NUMBER, when the caller knows it; a fork's pull request is not in the
# run's `pull_requests`, and its read-only token could re-run nothing anyway.
pr=${PR_NUMBER:-$(jq -r '.pull_requests[0].number // empty' <<<"$run")}
if [ "$event" != pull_request ] || [ -z "$pr" ]; then
  note "CI run $RUN_ID belongs to no pull request of $repo ($event)."
  decide none
fi

fetch pull "pulls/$pr"
title=$(jq -r .title <<<"$pull")
if [ "$(jq -r .state <<<"$pull")" != open ]; then
  note "Pull request #$pr is closed."
  decide none
fi
run_head=$(jq -r .head_sha <<<"$run")
if [ "$(jq -r .head.sha <<<"$pull")" != "$run_head" ]; then
  note "CI run $RUN_ID is for $run_head, no longer #$pr's head: its head's run reads the title as it is."
  decide none
fi
# Only the PR's newest run at its head owns its checks: a late completion of
# an older one re-runs nothing.
if [ -z "${runs:-}" ]; then
  fetch runs "actions/workflows/ci.yml/runs?head_sha=$run_head&event=pull_request&per_page=100" --paginate
fi
newest=$(jq -rs --arg pr "$pr" '[.[].workflow_runs[]
  | select(any(.pull_requests[]; .number == ($pr | tonumber)))][0].id // empty' <<<"$runs")
if [ -n "$newest" ] && [ "$newest" != "$RUN_ID" ]; then
  note "CI run $RUN_ID is not #$pr's newest at $run_head ($newest is): that one owns the checks."
  decide none
fi

# Every job of every attempt. An attempt copies each job it doesn't re-run, with
# a new id and the same times but none of its annotations: one execution is
# the jobs of one name that started at one time.
fetch jobs "actions/runs/$RUN_ID/jobs?filter=all&per_page=100" --paginate
jobs=$(jq -s '[.[].jobs[] | {id, name, run_attempt, conclusion, started_at: (.started_at // ""),
  check: (.check_run_url | split("/") | last | tonumber)}] | unique_by(.id)' <<<"$jobs")
# Each job's latest execution, the one the run's result is made of: `id`, its
# copy in the latest attempt (the one a re-run takes); `checks`, all its copies.
latest=$(jq '[group_by(.name)[] | (map(.started_at) | max) as $at | map(select(.started_at == $at))
  | (max_by(.run_attempt) + {checks: map(.check)})]' <<<"$jobs")
# Which check runs have annotations: one call for the run, not one a job.
fetch checks "commits/$run_head/check-runs?filter=all&per_page=100" --paginate
annotated=$(jq -s '[.[].check_runs[] | select(.output.annotations_count > 0) | .id]' <<<"$checks")

stale='[]'
records=0
# `<id>:<check>`: each annotated copy of a latest execution.
for pair in $(jq -r --argjson annotated "$annotated" '.[] | .id as $id | .checks[]
  | select(. as $check | $annotated | index($check)) | "\($id):\(.)"' <<<"$latest"); do
  id=${pair%%:*}
  fetch notes "check-runs/${pair#*:}/annotations?per_page=100" --paginate
  records=$((records + $(jq -s '[.[][] | select(.title == "pr-title")] | length' <<<"$notes")))
  read_title=$(jq -rs --arg now "$title" '[.[][] | select(.title == "pr-title") | .message
    | select(. != $now)] | first // empty' <<<"$notes")
  [ -n "$read_title" ] || continue
  jq -e --argjson id "$id" 'any(.[]; .id == $id)' <<<"$stale" >/dev/null && continue
  job=$(jq --argjson id "$id" '.[] | select(.id == $id) | del(.checks)' <<<"$latest")
  stale=$(jq --argjson job "$job" --arg read "$read_title" '. + [$job + {read: $read}]' <<<"$stale")
done
if [ "$records" = 0 ]; then
  # No step that reads the title ran, or the commit predates the records
  # (ticket 3927): what its jobs read is unknown, and a re-run of a commit
  # from before the records records nothing either, so nothing here could
  # tell when to stop. Said, not guessed.
  note "::warning::CI run $RUN_ID recorded no title its jobs read (none read it, or its commit predates the records); if #$pr's title changed after its ticket checks ran, re-run them by hand or push."
  decide none
fi
if [ "$(jq length <<<"$stale")" = 0 ]; then
  note "Every job of CI run $RUN_ID that read #$pr's title read it as it is."
  decide none
fi

# No loop: a job run twice since the latest retitle that still reads another
# title would read it a third time too.
fetch timeline "issues/$pr/timeline?per_page=100" --paginate
retitled=$(jq -rs '[.[][] | select(.event == "renamed") | .created_at] | max // ""' <<<"$timeline")
looping=$(jq -r --argjson jobs "$jobs" --arg since "$retitled" '
  .[] | . as $job
  | [$jobs[] | select(.name == $job.name and .started_at > $since) | .started_at] | unique | length
  | select(. >= 2) | "\($job.name)\t\($job.read)"' <<<"$stale")
if [ -n "$looping" ]; then
  while IFS=$'\t' read -r name read_title; do
    note "::warning::CI's job $name ran twice since #$pr's latest retitle and still read \"$read_title\"; not re-running it again."
  done <<<"$looping"
  decide none
fi

jq -r '.[] | "\(.name) read \"\(.read)\" (\(.conclusion))"' <<<"$stale" | while IFS= read -r line; do
  note "Stale: $line"
done
if jq -e 'any(.[]; .conclusion == "failure" or .conclusion == "cancelled" or .conclusion == "timed_out")' \
  <<<"$stale" >/dev/null; then
  rerun --failed
  decide failed
fi
job=$(jq -r 'sort_by(.name) | first | .id' <<<"$stale")
rerun --job "$job"
decide "job:$job"
