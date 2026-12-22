#!/usr/bin/env bash
# Each released minor version's llms-full.txt, from its GitHub Release
# (ticket 4250), run by pages.yml before `cargo xtask llms`, which lists
# them in llms.txt:
#
#   site/fetch-released-docs.sh DIR   writes DIR/v<x.y>/llms-full.txt for
#                                     each minor version, the copy of its
#                                     newest release that has one
#
# Each copy must be the one release.yml attested for that tag: a file put on
# a release by hand would be served as the engine's own docs, so it fails the
# build. A release without the file is skipped with a notice, and with no
# release at all it writes nothing. A failed call of `gh` fails the build, so a
# released version's page never vanishes by accident. `gh` reads
# GITHUB_REPOSITORY and GH_TOKEN; xtask's tests put a stub in its place.
set -euo pipefail

dir="${1:?the folder of the built site}"
repo="${GITHUB_REPOSITORY:?the repository, owner/name}"
file=llms-full.txt

# A public release of the engine a line, `X Y Z has|lacks`, newest first.
releases="$(gh api --paginate "repos/$repo/releases?per_page=100" --jq '
  .[] | select((.draft or .prerelease) | not)
  | (.tag_name | capture("^v(?<x>[0-9]+)\\.(?<y>[0-9]+)\\.(?<z>[0-9]+)$")) as $v
  | "\($v.x) \($v.y) \($v.z) \(if any(.assets[]; .name == "'"$file"'") then "has" else "lacks" end)"')"
releases="$(sort -k1,1nr -k2,2nr -k3,3nr <<<"$releases")"

while read -r x y z holds; do
  [ -n "$x" ] || continue
  to="$dir/v$x.$y"
  [ -f "$to/$file" ] && continue
  if [ "$holds" = lacks ]; then
    echo "::notice::the release v$x.$y.$z has no $file: skipped"
    continue
  fi
  mkdir -p "$to"
  gh release download "v$x.$y.$z" --repo "$repo" --pattern "$file" --dir "$to"
  if ! gh attestation verify "$to/$file" --repo "$repo" \
    --signer-workflow "$repo/.github/workflows/release.yml" \
    --source-ref "refs/tags/v$x.$y.$z" >/dev/null; then
    echo "::error::$file of the release v$x.$y.$z isn't the one release.yml built and attested"
    exit 1
  fi
  echo "v$x.$y: $file of v$x.$y.$z"
done <<<"$releases"
