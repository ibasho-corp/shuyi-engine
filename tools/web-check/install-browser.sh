#!/usr/bin/env bash
# Installs a Playwright browser (chromium unless named) and the system
# packages it needs, on a Debian or Ubuntu runner, with the Python that has
# Playwright:
#
#   bash tools/web-check/install-browser.sh "$RUNNER_TEMP/web-check/bin/python" [browser]
#
# Not `playwright install --with-deps`: it runs `apt-get update && apt-get
# install`, so one third-party apt source that fails the update (a runner
# image's packages.microsoft.com, engine ticket 3952) stops it before the
# install. Here the update only warns, and a last dry run fails the step if
# any package is still missing.

set -euo pipefail
python=$1
browser=${2:-chromium}

sudo apt-get update || echo "::warning::apt-get update failed for some source; installing from the lists it could refresh"
# The dry run simulates the install from apt's lists and names each
# missing package on a line of its own, indented by two spaces; it exits 1
# when it names any.
listed=$("$python" -m playwright install-deps --dry-run "$browser") || true
missing=$(printf '%s\n' "$listed" | sed -n 's/^  //p')
if [ -n "$missing" ]; then
  # shellcheck disable=SC2086 # one word a package
  sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends $missing
fi
"$python" -m playwright install "$browser"
"$python" -m playwright install-deps --dry-run "$browser"
