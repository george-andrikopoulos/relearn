#!/usr/bin/env bash
# [R:reconcile-wiring-at-start]: the hooks that this repository declares are switched on in this clone.
# Run it first in the build script, or as a SessionStart hook: a new clone starts with every hook off.
# Usage: hooks-are-live.sh       0 clean / 1 a finding / 2 could not check
set -u
root=$(git rev-parse --show-toplevel 2>/dev/null) && cd "$root" || { echo "cannot check: not a git checkout" >&2; exit 2; }
status=0; say() { echo "$1"; status=1; }
at=$(git config core.hooksPath || true); live=${at:-$(git rev-parse --git-path hooks)}
declared=$(git ls-files -- .githooks | awk -F/ 'NF == 2 && $2 ~ /^(pre|post|commit|prepare)-[a-z-]+$/')
if [ -n "$declared" ]; then
  [ "$(cd "$live" 2>/dev/null && pwd -P)" = "$(cd .githooks 2>/dev/null && pwd -P)" ] ||
    say ".githooks is tracked, and this clone does not use it: git config core.hooksPath .githooks"
  for h in $declared; do
    [ "$(git ls-files -s -- "$h" | cut -c1-6)" = 100755 ] || say "$h: not executable, so git skips it: git update-index --chmod=+x $h"
    grep -vE '^[ \t\r]*(#|$)' "$h" >/dev/null || say "$h: holds no command"
  done
fi
if [ -n "$(git ls-files -- .husky)" ]; then [[ $at == .husky* ]] || say ".husky is tracked, and this clone does not use it: run the prepare script"; fi
if [ -f .pre-commit-config.yaml ]; then
  grep -qs pre-commit "$live/pre-commit" .githooks/pre-commit || say ".pre-commit-config.yaml is here, and this clone does not use it: pre-commit install"
fi
if [ -f .claude/settings.json ]; then
  for f in $(grep -oE '"command"[ ]*:[ ]*"([^"\\]|\\.)*' .claude/settings.json | grep -oE '\.claude/[A-Za-z0-9_./-]+\.(sh|py|js|mjs)' | sort -u); do
    [ -f "$f" ] || [ -f "$HOME/$f" ] || say ".claude/settings.json runs $f, and it is not there"
  done
fi
exit $status
