#!/usr/bin/env bash
# The agent eval's numbers for its page (ticket 2884): summary.json from the
# data branch `eval-results` (ticket 2525, evals/README.md) to
# site/data/eval-summary.json, never committed, which
# templates/agent-eval.html reads. Only the summary is copied: never
# results.json, a transcript or a report.
#
# It reads the network, as fetch-changes.sh does, so it is no copy-*.sh,
# which the site gate runs before `zola check`: the page builds without it.
#
#   site/fetch-eval.sh        fetches the branch from `origin`; while it
#                             doesn't exist, copies nothing, and the page
#                             says there are no runs yet
#   site/fetch-eval.sh FILE   copies FILE instead (a made-up summary, as
#                             check-build.sh's)
set -euo pipefail

site_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
dest="$site_dir/data/eval-summary.json"
rm -f "$dest"

if [ $# -gt 0 ]; then
  cp "$1" "$dest"
  exit 0
fi

# `--exit-code` answers 2 for a branch that isn't there; any other failure
# (the network, the remote) fails the build rather than hiding the numbers.
status=0
git -C "$site_dir" ls-remote --exit-code origin refs/heads/eval-results >/dev/null || status=$?
case "$status" in
  0) ;;
  2)
    echo "No eval-results branch: the agent eval's page says there are no runs yet."
    exit 0
    ;;
  *)
    echo "::error::git ls-remote origin eval-results failed ($status)"
    exit 1
    ;;
esac
git -C "$site_dir" fetch -q --depth=1 origin eval-results
git -C "$site_dir" show FETCH_HEAD:summary.json >"$dest"
echo "Copied eval-results' summary.json to site/data/eval-summary.json."
