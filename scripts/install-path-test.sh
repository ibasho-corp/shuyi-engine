#!/usr/bin/env bash
# Holds the PATH line site/static/install.sh prints to the startup files
# each shell reads (ticket 3562): zsh's .zshrc; for bash, .bashrc and the
# first of .bash_profile, .bash_login and .profile that is there, as a login
# bash reads them; .profile for any other shell. Each case installs into a
# fresh home, whose install folder isn't on PATH.
#
# Usage: bash scripts/install-path-test.sh <install.sh> <folder of archives> <version>
# binaries.yml runs it on Linux and macOS.

set -u
script="$1"
from="$2"
version="$3"
failed=0

# check <shell> <files the home has, comma-separated or -> <files the line must name, in order>
check() {
  local home
  home=$(mktemp -d)
  if [ "$2" != - ]; then
    local file
    for file in ${2//,/ }; do touch "$home/$file"; done
  fi
  local said
  said=$(HOME="$home" SHELL="$1" PATH=/usr/bin:/bin SHUYI_INSTALL_FROM="$from" \
    sh "$script" --version "$version" 2>&1)
  local named
  named=$(printf '%s\n' "$said" | grep -o '>> ~/[.a-z_]*' | sed 's/^>> ~\///' | paste -sd ' ' -)
  if [ "$named" = "$3" ]; then
    echo "ok: $1 with ${2}: $named"
  else
    echo "::error::$1 with ${2}: the PATH line names '$named', not '$3'"
    printf '%s\n' "$said"
    failed=1
  fi
  rm -rf "$home"
}

check /bin/zsh - ".zshrc"
check /bin/bash - ".bashrc .profile"
check /bin/bash .bash_login ".bashrc .bash_login"
check /bin/bash .bash_login,.bash_profile ".bashrc .bash_profile"
check /bin/sh - ".profile"
exit "$failed"
