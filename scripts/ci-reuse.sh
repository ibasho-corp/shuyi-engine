#!/usr/bin/env bash
# A pull request's push that changes only docs reuses the code jobs of the
# PR's last CI run (ticket 3991, ADR-0226). Two commands:
#
#   decide  Which earlier CI run of this pull request to reuse, and which to
#           cancel. Run in a checkout (changes.yml's `detect`), it reads
#           RUN_ID (this run), HEAD_SHA (the PR's head), HEAD_REF (its
#           branch), HEAD_REPO (its repository, `owner/name`), GH_REPO or
#           GITHUB_REPOSITORY, GH_TOKEN. It walks the PR's earlier runs,
#           newest first:
#           - a run whose head differs from HEAD_SHA in more than docs-only
#             paths (scripts/ci-changes.sh), or whose head can't be fetched,
#             ends the walk: nothing older is reused;
#           - a run that was cancelled, or ended otherwise than in success,
#             failure or a timeout, is passed over, as is a run whose
#             `changes / detect` didn't succeed (every job after it skipped,
#             so it checked no code) and a run that reused another (its
#             `reuse` job ran): the walk goes on to older runs;
#           - the first other run is reused.
#           Every earlier run still going but the reused one is superseded.
#           Prints `reuse=<id or nothing>` and `supersede=<ids>`, and writes
#           them to GITHUB_OUTPUT when it is set.
#   wait    Waits for run REUSE to finish (and for a flaky re-run of it,
#           flaky-rerun.yml's), then exits 1 naming each of its jobs in JOBS
#           (top-level job names, space-separated) that failed, was
#           cancelled or timed out.
#
# POLL_SECONDS (10 for `decide`, 30 for `wait`) is the time between two
# reads of a run that is going. Notices go to standard error. Needs `gh`,
# `jq` and, for `decide`, `git`.
set -uo pipefail

repo=${GH_REPO:-${GITHUB_REPOSITORY:-}}
note() { printf '%s\n' "$*" >&2; }
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

if [ -z "$repo" ]; then
  note "::error::Neither GH_REPO nor GITHUB_REPOSITORY is set."
  exit 2
fi

# `fetch <var> <path> [gh args]`: GitHub's answer for repos/<repo>/<path>,
# or 1 when it gives none.
fetch() {
  local into=$1 path=$2 out
  shift 2
  out=$(gh api "repos/$repo/$path" "$@") || return 1
  printf -v "$into" '%s' "$out"
}

# The jobs of a run's latest attempt, as one JSON array.
run_jobs() {
  local pages
  fetch pages "actions/runs/$1/jobs?per_page=100" --paginate || return 1
  jq -s '[.[].jobs[]]' <<<"$pages"
}

# A job's name as ci.yml names the job: before a matrix leg's ` (…)` and a
# reusable workflow's ` / …`.
TOP='(.name | split(" / ")[0] | split(" (")[0])'

# Whether run $1 reused another: 0 yes, 1 no, 2 not known yet (its `changes
# / detect` hasn't finished) or not readable, 3 its `changes / detect` didn't
# succeed, so every job after it skipped and it ran no code at all.
reused_another() {
  local jobs detect
  jobs=$(run_jobs "$1") || return 2
  detect=$(jq -r '[.[] | select(.name == "changes / detect")][0]
    | if . == null then "" else "\(.status)/\(.conclusion)" end' <<<"$jobs")
  case "$detect" in
    completed/success) ;;
    completed/*) return 3 ;;
    *) return 2 ;;
  esac
  jq -e "any(.[]; $TOP == \"reuse\" and .conclusion != \"skipped\")" <<<"$jobs" >/dev/null
}

decide() {
  local missing=
  for var in RUN_ID HEAD_SHA HEAD_REF HEAD_REPO; do
    [ -n "${!var:-}" ] || missing="$missing $var"
  done
  if [ -n "$missing" ]; then
    note "::error::Not set:$missing."
    exit 2
  fi
  # shellcheck source=scripts/ci-changes.sh
  source "$here/ci-changes.sh"
  local poll=${POLL_SECONDS:-10} runs branch reuse= supersede=() walking=1
  branch=$(jq -rn --arg b "$HEAD_REF" '$b | @uri')
  if ! fetch runs "actions/workflows/ci.yml/runs?branch=$branch&event=pull_request&per_page=100"; then
    note "::warning::Could not list this pull request's CI runs: no run is reused or cancelled."
    say "" ""
    return
  fi
  # The PR's earlier runs, newest first: `<id> <head> <status> <conclusion>`.
  local list
  list=$(jq -r --argjson me "$RUN_ID" --arg from "$HEAD_REPO" '[.workflow_runs[]
    | select(.id < $me and .head_repository.full_name == $from)]
    | sort_by(-.id)[] | "\(.id) \(.head_sha) \(.status) \(.conclusion // "-")"' <<<"$runs")
  local id sha status conclusion
  while read -r id sha status conclusion; do
    [ -z "$id" ] && continue
    local going=0
    [ "$status" = completed ] || going=1
    if [ "$walking" = 1 ]; then
      if [ "$sha" != "$HEAD_SHA" ] && ! git cat-file -e "$sha^{commit}" 2>/dev/null &&
        ! git fetch --quiet --depth=1 origin "$sha" 2>/dev/null; then
        note "Run $id: its head $sha can't be fetched; nothing older is reused."
        walking=0
      elif ! CI_CLASSIFY_QUIET=1 ci_classify "$sha" "$HEAD_SHA"; then
        note "Run $id: its head $sha can't be compared with $HEAD_SHA; nothing older is reused."
        walking=0
      elif ci_touches_code; then
        note "Run $id: $sha..$HEAD_SHA changes code; nothing older is reused."
        walking=0
      else
        case "$status/$conclusion" in
          completed/success|completed/failure|completed/timed_out|*/-) ;;
          *)
            note "Run $id ($sha) ended $conclusion: passed over."
            [ "$going" = 1 ] && supersede+=("$id")
            continue
            ;;
        esac
        local tries=0 verdict
        while :; do
          reused_another "$id"
          verdict=$?
          [ "$verdict" != 2 ] && break
          tries=$((tries + 1))
          if [ "$tries" -gt 12 ]; then
            break
          fi
          note "Run $id: its changes job hasn't finished; asking again in ${poll}s."
          sleep "$poll"
        done
        case "$verdict" in
          0)
            note "Run $id ($sha) reused another: passed over."
            [ "$going" = 1 ] && supersede+=("$id")
            continue
            ;;
          3)
            note "Run $id ($sha): its changes job didn't succeed, so it ran no code: passed over."
            [ "$going" = 1 ] && supersede+=("$id")
            continue
            ;;
          1)
            note "Run $id ($sha, $status${conclusion:+ $conclusion}) differs from $HEAD_SHA in docs only: reused."
            reuse=$id
            walking=0
            continue
            ;;
          *)
            note "Run $id: whether it reused another can't be read; nothing older is reused."
            walking=0
            ;;
        esac
      fi
    fi
    if [ "$going" = 1 ]; then
      note "Run $id ($sha) is $status: superseded."
      supersede+=("$id")
    fi
  done <<<"$list"
  # `+`: bash 3.2 (macOS) calls an empty array unbound under `set -u`.
  say "$reuse" "${supersede[*]+${supersede[*]}}"
}

say() {
  printf 'reuse=%s\nsupersede=%s\n' "$1" "$2"
  if [ -n "${GITHUB_OUTPUT:-}" ]; then
    printf 'reuse=%s\nsupersede=%s\n' "$1" "$2" >>"$GITHUB_OUTPUT"
  fi
}

wait_for() {
  if [ -z "${REUSE:-}" ] || [ -z "${JOBS:-}" ]; then
    note "::error::REUSE and JOBS must be set."
    exit 2
  fi
  local poll=${POLL_SECONDS:-30} run status conclusion attempt sha
  local url="https://github.com/$repo/actions/runs/$REUSE"
  while :; do
    if ! fetch run "actions/runs/$REUSE"; then
      note "::warning::Could not read run $REUSE; asking again in ${poll}s."
      sleep "$poll"
      continue
    fi
    status=$(jq -r .status <<<"$run")
    if [ "$status" != completed ]; then
      note "Run $REUSE is $status: waiting ($url)."
      sleep "$poll"
      continue
    fi
    conclusion=$(jq -r '.conclusion // ""' <<<"$run")
    attempt=$(jq -r '.run_attempt // 1' <<<"$run")
    sha=$(jq -r .head_sha <<<"$run")
    # flaky-rerun.yml re-runs a first attempt that failed on a flaky cell
    # (ticket 2064): its verdict, and the attempt it starts, come first.
    if [ "$conclusion" = failure ] && [ "$attempt" = 1 ]; then
      local ended flaky age
      ended=$(jq -r .updated_at <<<"$run")
      if fetch flaky "actions/workflows/flaky-rerun.yml/runs?head_sha=$sha&event=workflow_run&per_page=20"; then
        if jq -e --arg ended "$ended" 'any(.workflow_runs[]; .created_at >= $ended and .status != "completed")' \
          <<<"$flaky" >/dev/null; then
          note "Run $REUSE failed; the flaky re-run is deciding: waiting."
          sleep "$poll"
          continue
        fi
        # jq reads the time: BSD `date` (macOS) has no `-d`.
        age=$(jq -rn --arg ended "$ended" 'now - ($ended | fromdateiso8601) | floor')
        if [ "$age" -lt 90 ] && ! jq -e --arg ended "$ended" 'any(.workflow_runs[]; .created_at >= $ended)' \
          <<<"$flaky" >/dev/null; then
          note "Run $REUSE failed ${age}s ago; waiting for the flaky re-run to start."
          sleep "$poll"
          continue
        fi
      fi
    fi
    break
  done
  local jobs bad
  if ! jobs=$(run_jobs "$REUSE"); then
    note "::error::Could not read run $REUSE's jobs; push again or re-run this job."
    exit 1
  fi
  bad=$(jq -r --arg names "$JOBS" "(\$names | split(\" \") | map(select(. != \"\"))) as \$want
    | .[] | select(($TOP) as \$top | \$want | index(\$top))
    | select(.conclusion == \"failure\" or .conclusion == \"cancelled\" or .conclusion == \"timed_out\")
    | \"\(.name): \(.conclusion)\"" <<<"$jobs")
  if [ -n "$bad" ]; then
    while IFS= read -r line; do
      note "::error::Reused run $REUSE: $line ($url)"
    done <<<"$bad"
    exit 1
  fi
  note "Run $REUSE's code jobs passed ($url): this run takes their result."
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    printf 'The code jobs were reused from [run %s](%s), whose head differs from this one in docs only.\n' \
      "$REUSE" "$url" >>"$GITHUB_STEP_SUMMARY"
  fi
}

case "${1:-}" in
  decide) decide ;;
  wait) wait_for ;;
  *)
    note "usage: ci-reuse.sh decide|wait"
    exit 2
    ;;
esac
