#!/usr/bin/env bash
# Makes a grid game with a `shuyi`, in the current folder, and holds it to
# the engine that `shuyi` was built as (ADR-0261): a release's names its
# version in Cargo.toml and its commit in playtest.yml's `uses:`, and any
# other build's names `main` in both. A build that doesn't know it is a
# release makes games that follow `main`, and nothing else would show it
# before the tag.
#
#   bash scripts/check-new-game.sh <shuyi> <folder> <version | main> [<commit>]
set -euo pipefail

shuyi=$1 folder=$2 engine=$3 commit=${4:-main}
"$shuyi" new "$folder" --template grid --no-input

if [ "$engine" = main ]; then
  dependency='shuyi = { git = "https://github.com/ibasho-corp/shuyi-engine", branch = "main" }'
else
  dependency="shuyi = \"$engine\""
  if ! [[ "$commit" =~ ^[0-9a-f]{40}$ ]]; then
    echo "::error::$commit is no commit of 40 digits"
    exit 1
  fi
fi
if ! grep -qxF "$dependency" "$folder/Cargo.toml"; then
  echo "::error::the new game's Cargo.toml doesn't say: $dependency"
  grep shuyi "$folder/Cargo.toml" || true
  exit 1
fi
uses="ibasho-corp/shuyi-engine/.github/workflows/playtest.yml@$commit "
if ! grep -qF "$uses" "$folder/.github/workflows/playtest.yml"; then
  echo "::error::the new game's playtest.yml doesn't call $uses"
  grep uses: "$folder/.github/workflows/playtest.yml" || true
  exit 1
fi
echo "The new game is on $engine, its workflow at $commit."
