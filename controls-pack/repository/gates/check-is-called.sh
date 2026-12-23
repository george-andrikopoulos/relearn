#!/usr/bin/env bash
# [R:wired-artifact], [R:signal-needs-a-consequence]: a script whose name says that it checks something, and
# that no other tracked file runs. It is green because it never runs.
# Usage: check-is-called.sh [PATHSPEC ...]      (default: scripts tools ci hack .github .githooks)
# 0 clean / 1 a finding / 2 could not check. A check for a person to run says so in its first lines:
#   # run-by-hand: who, and when
set -u
[ $# -gt 0 ] || set -- scripts tools ci hack .github .githooks
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
status=0
while IFS= read -r f; do
  base=${f##*/} stem=${f##*/}; stem=${stem%.*} dir=${f%/*}
  head -15 "$f" | grep 'run-by-hand: *[^ ]' >/dev/null && continue
  git grep -qF -e "$base" -- ':!*.md' ':!*.mdx' ":!$f" && continue
  # Without its extension, as a module or an npm entry is called.
  git grep -qE -e "(^|[^A-Za-z0-9_-])$stem([^A-Za-z0-9_.-]|$)" -- '*.json' '*.py' '*.yml' '*.yaml' '*.toml' '*akefile*' ":!$f" && continue
  # In a folder that is run as a whole.
  git grep -qE -e "$dir/?\"?/?\*" -- ':!*.md' && continue
  echo "$f: a check that nothing runs"; status=1
done < <(git ls-files -- "$@" | grep -E '(^|/)(check|verify|validate|lint|audit)([-_][A-Za-z0-9_-]+)?\.(sh|bash|py|js|mjs|ts|ps1)$')
exit $status
