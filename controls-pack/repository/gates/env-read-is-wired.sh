#!/usr/bin/env bash
# [R:verify-through-production-path]: a setting that the program reads and no production wiring sets.
# Either it is a stand-in (a developer override that tests use and production does not), or it was
# forgotten in the start script. Both let a test pass on a path that production never takes.
# Usage: env-read-is-wired.sh REPO SOURCE_PATHSPEC WIRING_PATHSPEC...
#   env-read-is-wired.sh . 'src/' run.sh Dockerfile 'deploy/*.service'
# 0 clean / 1 an unwired name / 2 could not check. Mark a wanted one on its line in the source: `stand-in: why`.
set -u
[ $# -ge 3 ] || { echo "usage: $0 REPO SOURCE WIRING..." >&2; exit 2; }
cd "$1" || exit 2; src=$2; shift 2
[ -n "$(git ls-files -- "$src")" ] || { echo "cannot check: no tracked source in $src" >&2; exit 2; }
[ -n "$(git ls-files -- "$@")" ] || { echo "cannot check: no tracked wiring in: $*" >&2; exit 2; }
read_call='(env::var(_os)?\(|getenv\(|Getenv\(|LookupEnv\(|environ(\.get\(|\[)|process\.env\.|System\.getenv\()'
names=$(git grep -hE "$read_call" -- "$src" | grep -v 'stand-in:' |
  grep -oE "$read_call *[\"']?[A-Z][A-Z0-9_]+[\"']?" | grep -oE '[A-Z][A-Z0-9_]+["'\'']?$' | tr -d "\"'" | sort -u)
status=0
for n in $names; do
  # Set by the operating system or the user's shell, not by a deployment.
  case $n in PATH|HOME|USER|USERNAME|USERPROFILE|APPDATA|LOCALAPPDATA|PROGRAMDATA|TMPDIR|TEMP|TMP|SHELL|LANG|TERM|NO_COLOR) continue ;; esac
  git grep -qwF -e "$n" -- "$@" || { echo "$n: read in $src, set by none of the wiring files"; status=1; }
done
exit $status
