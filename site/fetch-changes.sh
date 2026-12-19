#!/usr/bin/env bash
# Fetches the live site's change feed for `cargo xtask changes --previous`
# (ticket 3455, ADR-0169), run by pages.yml:
#
#   site/fetch-changes.sh BASE DIR   writes DIR/changes.json and
#                                    DIR/listing.json from BASE/changes/
#
# A 404 leaves the file out: the site has no feed yet, and the next entry
# starts it. Any other failure (a 5xx after retries, no network) fails, so
# a build never starts the feed over by accident.
set -euo pipefail

base="${1:?the address of the site}"
dir="${2:?the folder to write in}"
case "$base" in */) ;; *) base="$base/" ;; esac
mkdir -p "$dir"

for file in changes.json listing.json; do
  url="${base}changes/$file"
  status="$(curl -sS --retry 40 --retry-delay 10 --retry-all-errors -o "$dir/$file" -w '%{http_code}' "$url" || true)"
  case "$status" in
    200) echo "fetched $url" ;;
    404)
      rm -f "$dir/$file"
      echo "$url is not there yet (404): the feed starts with this build"
      ;;
    *)
      echo "::error::fetching $url answered ${status:-nothing}: the feed's history can't be read, so this build stops"
      exit 1
      ;;
  esac
done
