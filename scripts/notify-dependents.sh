#!/usr/bin/env bash
# Starts each dependent's workflow with the engine's commit (ADR-0045,
# ADR-0290). Called by pages.yml's `notify` job and by
# notify-dependents.yml, which give it GH_TOKEN, DEPENDENTS and SHA.
# A dependent's problem is a warning, never a red `main`.
set -e

if [ -z "$GH_TOKEN" ]; then
  echo "::notice::No DEPENDENTS_DISPATCH_TOKEN in the dependents environment; nobody is notified."
  exit 0
fi
if [ -z "$(printf '%s' "$DEPENDENTS" | tr -d '[:space:]')" ]; then
  echo "::notice::DEPENDENT_WORKFLOWS is empty; nobody is notified."
  exit 0
fi
printf '%s\n' "$DEPENDENTS" | while read -r repo file rest; do
  case "$repo" in '' | '#'*) continue ;; esac
  if [ -z "$file" ] || [ -n "$rest" ]; then
    echo "::warning::DEPENDENT_WORKFLOWS line not \`owner/repo workflow-file\`: $repo $file $rest"
    continue
  fi
  if out=$(gh workflow run "$file" --repo "$repo" --ref main -f engine_sha="$SHA" 2>&1); then
    echo "Started $file in $repo with engine_sha=$SHA"
  else
    echo "::warning::Could not start $file in $repo: $(printf '%s' "$out" | tr '\n' ' ')"
  fi
done
