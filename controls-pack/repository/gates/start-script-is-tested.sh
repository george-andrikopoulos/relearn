#!/usr/bin/env bash
# [R:verify-through-production-path]: the script that starts the service in production, which no test and no
# CI step runs. The settings pass through it, so every test goes round the line where they break.
# It reads ENTRYPOINT and CMD of each Dockerfile, ExecStart of each unit, each Procfile, and run.sh of a
# Home Assistant add-on or an s6 service, and keeps the ones that name a tracked script.
# Usage: start-script-is-tested.sh [PATHSPEC of the tests ...]
#   default: tests/ test/ e2e/ spec/ .github/workflows .gitlab-ci.yml, and scripts with test, smoke or check in their name
# 0 clean / 1 a finding / 2 could not check. Accept one in the first lines of the script:
#   # tested-by: what runs it, and where
# It does not know whether the test passes the settings that production passes.
set -u
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
cd "$(git rev-parse --show-toplevel)" || exit 2
if [ $# -gt 0 ]; then tests=$(git ls-files -- "$@")
else tests=$(git ls-files | grep -E '(^|/)(tests?|e2e|spec|__tests__)/|^\.github/workflows/|^\.gitlab-ci|(^|/)[^/]*(test|smoke|check)[^/]*\.(sh|bash|bats|py|js|ts|ps1)$|(^|/)(Makefile|justfile)$|(^|/)(docker-)?compose[^/]*test[^/]*\.ya?ml$'); fi
# Examples and test images are not production.
wiring=$(git ls-files | grep -E '(^|/)([^/]*Dockerfile[^/]*|Procfile|[^/]+\.service|config\.(ya?ml|json))$|/(s6-rc|services)\.d/[^/]+/run$' | grep -vE '(^|/)(tests?|testdata|examples?|e2e|spec|vendor|node_modules|\.devcontainer|docs?)/|[Tt]est|[Dd]ev|\.ci')
status=0 seen=0
check() { # check WHERE SCRIPT
  local where=$1 script=$2 base=${2##*/} runner
  [ "$base" != run ] || { base=${script%/run}; base=${base##*/}/run; } # `run` alone is a word in every workflow
  seen=1
  head -15 "$script" | grep 'tested-by: *[^ ]' >/dev/null && return
  # A test names it, or starts the image or the unit that it belongs to.
  while IFS= read -r runner; do
    [ -n "$runner" ] && [ ! "$runner" -ef "$script" ] || continue
    grep -vE '^[[:space:]]*(#|//)' "$runner" | grep -qE -e "(^|[^A-Za-z0-9_-])${base//./\\.}([^A-Za-z0-9_-]|$)" && return
    grep -vE '^[[:space:]]*(#|//)' "$runner" | grep -qE 'docker(-| )compose .*(up|run)|(docker|podman) run |systemctl (re)?start|testcontainers|GenericContainer' && return
  done <<<"$tests"
  echo "$where: $script starts the service, and no test runs it"; status=1
}
while IFS= read -r w; do
  [ -n "$w" ] || continue
  case $w in
  */run) check "$w" "$w"; continue ;;
  *config.yaml | *config.yml | *config.json) # an add-on: its manifest has a slug, and run.sh lies beside it
    dir=$(dirname "$w"); grep -qE '^ *"?slug"?:' "$w" && for s in "$dir/run.sh" "$dir/rootfs/run.sh"; do git ls-files --error-unmatch -- "$s" >/dev/null 2>&1 && check "$w" "${s#./}"; done; continue ;;
  esac
  while IFS= read -r base; do
    script=$(git ls-files -- "$(dirname "$w")/$base" | head -1); [ -n "$script" ] || script=$(git ls-files -- "*/$base" "$base" | head -1)
    [ -z "$script" ] || check "$w" "$script"
  done < <(grep -hE '^(ENTRYPOINT|CMD|ExecStart=|[a-z]+: )' "$w" | grep -oE '[A-Za-z0-9_.-]+\.(sh|bash|py|js|ps1)\b|[A-Za-z0-9_-]*entrypoint' | sort -u)
done <<<"$wiring"
[ $seen = 1 ] || { echo "cannot check: no start script found" >&2; exit 2; }
exit $status
