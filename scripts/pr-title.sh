#!/usr/bin/env bash
# Prints the pull request's title as it is now (ticket 2051, ADR-0092). A
# re-run of a job keeps the event that started the run, and with it the
# title from before a retitle; GitHub's answer has the new one. Falls back
# to the event's title when GitHub can't be asked.
#
# Reads PR_NUMBER and PR_TITLE (the event's title), and GITHUB_REPOSITORY.
#
# `--notice <title>` records the title a step read, as a `pr-title`
# annotation on its job (ticket 3927): `scripts/pr-title-rerun.sh` compares
# it with the title now to tell which jobs read one that is gone. `%`, CR
# and LF are escaped as GitHub's workflow commands read them.
set -uo pipefail
if [ "${1:-}" = "--notice" ]; then
  pct='%'
  cr=$'\r'
  lf=$'\n'
  message=${2-}
  message=${message//"$pct"/%25}
  message=${message//"$cr"/%0D}
  message=${message//"$lf"/%0A}
  printf '::notice title=pr-title::%s\n' "$message"
  exit 0
fi
if title=$(gh api "repos/$GITHUB_REPOSITORY/pulls/$PR_NUMBER" --jq .title 2>/dev/null) &&
  [ -n "$title" ]; then
  printf '%s\n' "$title"
else
  printf '%s\n' "$PR_TITLE"
fi
