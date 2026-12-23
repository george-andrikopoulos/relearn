#!/usr/bin/env bash
# [R:evidence-must-discriminate], [R:guarantee-needs-a-reader]: the tests that came with a change must fail
# without it. A test that is green on both sides would be green if the fix were wrong.
# Usage: fix-fails-without-it.sh BASE COMMAND...       fix-fails-without-it.sh origin/main cargo test
# Checks HEAD out in a second worktree and runs COMMAND: it must pass. Then it puts every changed file that is
# not a test back to BASE and runs it again: it must fail. The end of that second run is shown. Read it: a
# test that only stops compiling has failed for the wrong reason.
# 0 the tests see the change / 1 they do not / 2 could not check
set -u
[ $# -ge 2 ] && base=$(git rev-parse -q --verify "$1^{commit}") || { echo "usage: $0 BASE COMMAND..." >&2; exit 2; }
shift; cd "$(git rev-parse --show-toplevel)" || exit 2
tests=${TESTS:-'(^|/)(tests?|spec|__tests__|testdata)/|[_.-](test|spec)s?\.[a-z]+$|(^|/)test_[^/]*$'}
changed=$(git diff --name-only --no-renames "$base" HEAD | grep -vE '\.(md|txt)$')
source=$(grep -vE "$tests" <<<"$changed"); [ -n "$source" ] || { echo "cannot check: no source changed" >&2; exit 2; }
while IFS= read -r f; do
  git diff -U0 "$base" HEAD -- "$f" | grep -E '^\+.*#\[(tokio::)?test\]' >/dev/null && { echo "cannot check: $f holds the fix and its test; move the test to tests/" >&2; exit 2; }
done <<<"$source"
grep -qE "$tests" <<<"$changed" || { echo "the change brings no test"; exit 1; }
tree=$(mktemp -d) || exit 2; trap 'git worktree remove --force "$tree/w" >/dev/null 2>&1; rm -rf "$tree"' EXIT
git worktree add -q --detach "$tree/w" HEAD || exit 2
( cd "$tree/w" && "$@" ) > "$tree/with" 2>&1 || { tail -20 "$tree/with" >&2; echo "cannot check: the command fails with the change in place" >&2; exit 2; }
while IFS= read -r f; do git -C "$tree/w" checkout -q "$base" -- "$f" 2>/dev/null || rm -f -- "$tree/w/$f"; done <<<"$source"
if ( cd "$tree/w" && "$@" ) > "$tree/without" 2>&1; then echo "the tests pass without the change, so they say nothing about it"; exit 1; fi
echo "without the change:" >&2; tail -5 "$tree/without" >&2
exit 0
