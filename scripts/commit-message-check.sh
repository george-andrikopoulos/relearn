#!/usr/bin/env bash
# commit-message-check.sh — refuse a commit whose message carries tool attribution.
#
#   bash scripts/commit-message-check.sh <detector.sh> <message file>   # 0 clean / 1 refused / 2 could not check
#   bash scripts/commit-message-check.sh --self-test                    # real commits, both directions
#
# `[R:no-tool-attribution-in-public-artefacts]`. The generated detector
# `no-tool-attribution.sh` reads a file write. A message given to `git commit -m`
# is never written by a tool, so on 2026-12-21 seven commits carried an
# assistant trailer past it. `.githooks/commit-msg` hands the message here, and
# this hands it to that same detector as if it were a file. The pattern stays in
# the rule file, and this script never quotes it.
#
# A detector that is missing or fails has checked nothing, so the commit stops.
#
# WHAT IT CANNOT SEE. A commit made with --no-verify, one replayed by `git
# rebase` without an edited message, one made in a clone that has not set
# core.hooksPath, and one made on GitHub.
#
# No `set -e`: every status is read where it is produced.

set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

check() {
    local detector=$1 file=$2 message payload rc
    [ -f "$detector" ] || { echo "[commit-message] could not check: the detector is missing" >&2; return 2; }
    [ -r "$file" ] || { echo "[commit-message] could not check: the message file is unreadable" >&2; return 2; }
    command -v jq >/dev/null 2>&1 || { echo "[commit-message] could not check: jq is not on PATH" >&2; return 2; }

    # `git commit -v` appends the diff below a scissors line and drops both.
    message=$(sed '/^# -\{8,\} >8 -\{8,\}$/,$d' "$file") || { echo "[commit-message] could not read the message" >&2; return 2; }
    payload=$(printf '%s' "$message" | jq -Rs '{tool_name: "Write", tool_input: {file_path: "COMMIT_EDITMSG", content: .}}') \
        || { echo "[commit-message] could not build the detector's input" >&2; return 2; }

    bash "$detector" <<<"$payload"
    rc=$?
    case "$rc" in
        0) return 0 ;;
        2) echo "[commit-message] Commit refused. Remove the line from the message and commit again." >&2
           return 1 ;;
        *) echo "[commit-message] could not check: the detector failed (exit $rc)" >&2
           return 2 ;;
    esac
}

# Real `git commit`s in a throwaway repository, through this checkout's own hook.
self_test() {
    local tmp failed=0 local_env hook="$ROOT/.githooks/commit-msg"
    [ -f "$hook" ] || { echo "[commit-message] self-test: $hook is missing" >&2; return 2; }
    # Git exports GIT_DIR to a hook run from a linked worktree. Inherited here,
    # it would send the commits below to that repository, not the throwaway one.
    local_env=$(git rev-parse --local-env-vars) && [ -n "$local_env" ] || return 2
    # shellcheck disable=SC2086 # one variable name per word, split on purpose
    unset $local_env
    tmp=$(mktemp -d) || return 2
    trap 'rm -rf -- "${tmp:?}"' RETURN
    mkdir -p "$tmp/repo" "$tmp/hooks" || return 2
    printf '#!/usr/bin/env bash\nexec bash "%s" "$@"\n' "$hook" > "$tmp/hooks/commit-msg"
    chmod +x "$tmp/hooks/commit-msg"

    g() { git -C "$tmp/repo" -c core.hooksPath="$tmp/hooks" -c user.name=self-test -c user.email=self-test@invalid "$@"; }
    g init -q || return 2

    # expect <name> <refused|made> <git commit arguments...>
    expect() {
        local name=$1 want=$2 before after got
        shift 2
        before=$(g rev-parse -q --verify HEAD)
        g commit -q --allow-empty "$@" > "$tmp/out" 2>&1
        after=$(g rev-parse -q --verify HEAD)
        if [ "$before" = "$after" ]; then got=refused; else got=made; fi
        if [ "$got" != "$want" ]; then
            echo "[commit-message] self-test FAILED: $name was $got, wanted $want" >&2
            failed=1
        fi
    }

    # Assembled here so that no line of this file is itself the thing it refuses.
    local key='Co-Authored-By:' tool='Claude <noreply@anthropic.com>'
    expect "a plain message" made -m "fix: one thing"
    expect "a person's trailer" made -m "fix: two" -m "$key A Person <person@example.com>"
    expect "prose naming the trailer" made -m "docs: count the $key trailer with git log"
    expect "an assistant trailer in -m" refused -m "fix: three" -m "$key $tool"
    expect "an assistant trailer by --trailer" refused -m "fix: four" --trailer "$key $tool"
    expect "a session line" refused -m "fix: five" -m "Claude-Session"": https://example.invalid/0"
    printf 'fix: six\n\n%s %s\n' "$key" "$tool" > "$tmp/message"
    expect "an assistant trailer in -F" refused -F "$tmp/message"
    expect "an amend that adds one" refused --amend -m "fix: seven" -m "$key $tool"

    # A check that did not run is not a pass.
    printf 'fix: eight\n' > "$tmp/message"
    check "$tmp/absent.sh" "$tmp/message" 2>/dev/null
    [ $? -eq 2 ] || { echo "[commit-message] self-test FAILED: a missing detector was not exit 2" >&2; failed=1; }
    printf 'exit 1\n' > "$tmp/broken.sh"
    check "$tmp/broken.sh" "$tmp/message" 2>/dev/null
    [ $? -eq 2 ] || { echo "[commit-message] self-test FAILED: a failing detector was not exit 2" >&2; failed=1; }

    [ "$failed" -eq 0 ] || return 1
    echo "[commit-message] self-test ok — 5 assistant attributions refused, 3 other messages committed, 2 broken detectors not a pass."
}

if [ "${1:-}" = "--self-test" ]; then
    self_test
    exit $?
fi
[ $# -eq 2 ] || { echo "usage: commit-message-check.sh <detector.sh> <message file> | --self-test" >&2; exit 2; }
check "$1" "$2"
