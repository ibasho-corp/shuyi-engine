#!/usr/bin/env bash
# The Shuyi Crew pin's watcher (tickets 3772 and 3775), run by
# .github/workflows/crew-watch.yml: compares Shuyi Crew's newest release with
# the release the engine pins (the `shuyi-crew` version
# tools/crew/Cargo.lock holds, which its Cargo.toml requires exactly), and keeps one open issue
# labelled `crew-pin` while the pin is behind, listing the Shuyi Crew PRs
# between their tags (`v<version>`). It closes the issue when the pin
# reaches it.
#
# Reads, from the environment:
#   GH_TOKEN  a token that reads Shuyi Crew (public) and writes this
#             repository's issues: the workflow's GITHUB_TOKEN
#   GH_REPO   this repository, `owner/name`
#   PIN       the pinned version; by default tools/crew/Cargo.lock's `shuyi-crew`
#   APPLY     `true` to create, edit or close the issue; otherwise a dry run
#   CREW_SHA  the commit Shuyi Crew's release workflow sent (crew#0006), or
#             empty
#   RUN_URL   the run, for the issue's last line; may be empty
#   CREATOR   the login whose issues are the watcher's; by default the
#             workflow token's, github-actions[bot]
#
# Every value comes in through the environment, never into the script.
set -euo pipefail

crew=ibasho-corp/shuyi-crew
label=crew-pin
: "${GH_REPO:?GH_REPO is this repository, owner/name}"
# Cargo writes the lock: each `[[package]]` has its `name`, then its
# `version`.
locked() {
  awk '/^\[\[package\]\]/ { named = 0 }
    /^name = "shuyi-crew"$/ { named = 1 }
    named && /^version = / { gsub(/"/, "", $3); print $3; exit }' tools/crew/Cargo.lock
}
pin=${PIN:-$(locked)}
apply=${APPLY:-false}
crew_sha=${CREW_SHA:-}
run_url=${RUN_URL:-}

version='^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'
if ! [[ $pin =~ $version ]]; then
  echo "::error::the pin \`$pin\` is not a version (tools/crew/Cargo.lock's shuyi-crew)"
  exit 1
fi
if [ -n "$crew_sha" ] && ! [[ $crew_sha =~ ^[0-9a-f]{40}$ ]]; then
  echo "::warning::crew_sha \`$crew_sha\` is not a full commit; ignored"
  crew_sha=
fi

# The newest full release (neither a draft nor a prerelease), tagged
# `v<version>`. Any failure stops the run: the pin is a release, so Shuyi
# Crew has one.
if ! tag=$(gh api "repos/$crew/releases/latest" --jq .tag_name 2>&1); then
  echo "::error::reading Shuyi Crew's newest release failed: $tag"
  exit 1
fi
newest=${tag#v}
if [ "$tag" = "$newest" ] || ! [[ $newest =~ $version ]]; then
  echo "::error::Shuyi Crew's newest release is tagged \`$tag\`, not v<version>"
  exit 1
fi
what="newest release, $tag"
if ! base=$(gh api "repos/$crew/commits/v$pin" --jq .sha 2>&1); then
  echo "::error::Shuyi Crew has no tag v$pin, the pin's: $base"
  exit 1
fi
target=$(gh api "repos/$crew/commits/$tag" --jq .sha)

ahead=$(gh api "repos/$crew/compare/$base...$target" --jq .ahead_by)
# The watcher's own issues: open, labelled, opened by the workflow's token
# (CREATOR) and carrying its marker, so an issue someone else opened, or
# labelled, or quoted the marker in, is never edited or closed. The issues
# endpoint, not `gh issue list`: that reads the search index, which can miss
# an issue created a moment before, and a second run would open another.
marker="<!-- crew-pin:v1 "
creator=${CREATOR:-github-actions[bot]}
issues=$(gh api --paginate "repos/$GH_REPO/issues?labels=$label&state=open&per_page=100" \
  --jq ".[] | select(.pull_request | not) | select(.user.login == \"$creator\")
    | select((.body // \"\") | contains(\"$marker\")) | .number")
open=$(sort -n <<<"$issues")
issue=$(head -n 1 <<<"$open")

summary() {
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then printf '%s\n' "$@" >> "$GITHUB_STEP_SUMMARY"; fi
  printf '%s\n' "$@"
}

summary "## Crew watch" "" \
  "Shuyi Crew's $what: \`${target:0:8}\`; the pin: $pin (\`${base:0:8}\`); $ahead commit(s) past the pin."
if [ -n "$crew_sha" ]; then
  summary "" "Shuyi Crew's release workflow sent \`${crew_sha:0:8}\`."
fi

# Only one issue stays open: the oldest is kept, any other closed.
close_extras() {
  local n
  for n in $(tail -n +2 <<<"$open"); do
    gh issue close "$n" --repo "$GH_REPO" --comment "A duplicate of #$issue: one \`$label\` issue stays open."
  done
}

if [ "$ahead" = 0 ]; then
  summary "" "The pin is at Shuyi Crew's $what: nothing to move."
  if [ "$apply" != true ]; then
    summary "" "Dry run: no issue is changed."
    exit 0
  fi
  for n in $open; do
    gh issue close "$n" --repo "$GH_REPO" \
      --comment "The pin reached Shuyi Crew's $what (\`${target:0:8}\`): nothing to move."
  done
  exit 0
fi

# The Shuyi Crew PRs past the pin, oldest first: the merged PR of each commit.
# A title goes in a code span, where GitHub makes no mention of a `@`, and
# its `|` is escaped, which a table would read as a cell.
# Every page of the comparison (one holds at most 250 commits), read before
# the loop, so a failed read stops the run instead of listing nothing.
shas=$(gh api --paginate "repos/$crew/compare/$base...$target?per_page=100" --jq '.commits[].sha')
rows=$(mktemp)
loose=0
for sha in $shas; do
  prs=$(gh api "repos/$crew/commits/$sha/pulls" \
    --jq '.[] | select(.merged_at != null) | "\(.number)\t\(.title)"')
  if [ -z "$prs" ]; then
    loose=$((loose + 1))
  else
    printf '%s\n' "$prs" >> "$rows"
  fi
done
sort -n -u -t $'\t' -k1,1 "$rows" -o "$rows"
count=$(grep -c . "$rows" || true)
plural=PRs
[ "$count" = 1 ] && plural=PR

title="Crew pin: $pin → $newest ($count Shuyi Crew $plural)"
body=$(mktemp)
{
  echo "Shuyi Crew's $what is at \`${target:0:8}\` ($target); the engine pins $pin (\`tools/crew/Cargo.toml\` and its \`Cargo.lock\`)."
  echo
  echo "Move the pin with a PR titled \`Crew pin: $pin → $newest\`, as the \`work-ticket\` skill's *A Crew pin PR* and \`docs/crew-pins.md\`'s *How a pin moves* say: its ledger section takes one decision for each PR below (\`fixed: …\`, \`adopt → NNNN\` or \`nothing for the engine: …\`)."
  echo
  echo "| Shuyi Crew PR | What |"
  echo "| --- | --- |"
  while IFS=$'\t' read -r number what_pr; do
    what_pr=${what_pr//\`/\'}
    what_pr=${what_pr//|/\\|}
    echo "| $crew#$number | \`$what_pr\` |"
  done < "$rows"
  if [ "$loose" -gt 0 ]; then
    echo
    echo "Commits with no merged PR: $loose."
  fi
  echo
  if [ -n "$crew_sha" ]; then
    echo "Sent by Shuyi Crew's release workflow: \`${crew_sha:0:8}\`."
  fi
  echo "Last checked $(date -u +%Y-%m-%dT%H:%MZ)${run_url:+ by $run_url}."
  echo
  echo "${marker}pin=$pin target=$target -->"
} > "$body"

summary "" "### $title" ""
cat "$body"
if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then cat "$body" >> "$GITHUB_STEP_SUMMARY"; fi

if [ "$apply" != true ]; then
  echo "Dry run: no issue is changed."
  exit 0
fi
if [ -n "$issue" ]; then
  close_extras
  gh issue edit "$issue" --repo "$GH_REPO" --title "$title" --body-file "$body"
  echo "Edited #$issue."
else
  gh label create "$label" --repo "$GH_REPO" --color 5319e7 \
    --description "The Shuyi Crew pin is behind its newest release (crew-watch.yml)" 2>/dev/null || true
  gh issue create --repo "$GH_REPO" --title "$title" --body-file "$body" --label "$label"
fi
