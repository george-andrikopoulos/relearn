#!/usr/bin/env bash
# [R:definition-of-done-every-change]: a `fix:` or `feat:` commit that changes source also changes a test and
# a standing document, in the same commit. A commit that rightly does not says why in a trailer:
#   Not-recorded: the log text only
# Usage: change-ships-with-its-record.sh BASE       checks BASE..HEAD, merges left out
# 0 clean / 1 a finding / 2 could not check
# Settings: RECORDS (an ERE of the documents that count), SOURCE (an ERE of the files that are source)
set -u
records=${RECORDS:-'^(FEATURES|TODO|ARCHITECTURE|CHANGELOG|CLAUDE)\.md$'}
source=${SOURCE:-'\.(rs|go|py|ts|tsx|js|mjs|java|kt|c|h|cc|cpp|sh|sql)$'}
tests='(^|/)(tests?|spec|__tests__|testdata)/|[_.-](test|spec)s?\.[a-z]+$|(^|/)test_[^/]*$'
inline='^\+.*(#\[(tokio::)?test\]|#\[test_case|proptest!|def test_|func Test|@Test\b|\b(it|test)\()'
[ $# -eq 1 ] && commits=$(git rev-list --no-merges "$1..HEAD" 2>/dev/null) || { echo "usage: $0 BASE (a commit that is here)" >&2; exit 2; }
status=0
for c in $commits; do
  grep -qE '^(fix|feat)(\([^)]*\))?!?: ' <<<"$(git show -s --format=%s "$c")" || continue
  [ -z "$(git show -s --format='%(trailers:key=Not-recorded,valueonly)' "$c" | tr -d '[:space:]')" ] || continue
  files=$(git show --format= --name-only "$c")
  grep -vE "$tests" <<<"$files" | grep -E "$source" >/dev/null || continue
  missing=
  grep -qE "$tests" <<<"$files" || git show --format= -U0 "$c" | grep -E "$inline" >/dev/null || missing=" a test"
  grep -qE "$records" <<<"$files" || missing="$missing${missing:+ and} a standing document"
  [ -z "$missing" ] || { echo "${c:0:12}: changes source without$missing"; status=1; }
done
exit $status
