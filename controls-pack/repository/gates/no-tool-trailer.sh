#!/usr/bin/env bash
# [R:no-tool-attribution-in-public-artefacts]: a commit in BASE..HEAD credits a tool, in a trailer, in a
# "Generated with" line, or as its author. Run it before the push, over what the push adds.
# Usage: no-tool-trailer.sh BASE       0 clean / 1 a finding / 2 could not check
set -u
[ $# -eq 1 ] && git rev-parse -q --verify "$1^{commit}" >/dev/null || { echo "usage: $0 BASE" >&2; exit 2; }
tool='(claude|anthropic|copilot|cursoragent|cursor agent|codex|chatgpt|openai|gemini|devin|aider|windsurf)'
credit='%(trailers:key=Co-Authored-By,valueonly)%(trailers:key=Assisted-By,valueonly)%(trailers:key=Generated-By,valueonly)'
status=0
for c in $(git rev-list "$1..HEAD"); do
  by=
  grep -qiE "$tool" <<<"$(git show -s --format="$credit" "$c")" && by="$by trailer"
  grep -qiE "^[^A-Za-z0-9]*generated (with|by) .*$tool" <<<"$(git show -s --format=%B "$c")" && by="$by line"
  grep -qiE "$tool" <<<"$(git show -s --format='%an <%ae>%n%cn <%ce>' "$c")" && by="$by author"
  [ -z "$by" ] || { echo "${c:0:12}: credits a tool:$by"; status=1; }
done
exit $status
