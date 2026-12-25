#!/usr/bin/env bash
# [R:review-against-contract-not-plan]: a review agent is started without the behaviour contract of the project.
# Register for Agent|Task under PreToolUse. Exit 2 tells the model to name it. CONTRACT is the file (FEATURES.md).
# It does not see a review in the same session, or whether the reviewer used the contract.
set -uo pipefail
fail() { echo "[review-names-its-contract] $1; the hook did not run." >&2; exit 1; }
command -v jq >/dev/null || fail "jq is not on PATH"
contract=${CONTRACT:-FEATURES.md}
input=$(cat) || fail "cat could not read the payload"
jq -e 'type == "object"' >/dev/null 2>&1 <<<"$input" || fail "the payload is empty or no JSON object"
get() { jq -r "$1 // \"\"" <<<"$input" | tr -d '\r'; }
case $(get .tool_name) in Agent | Task) ;; *) exit 0 ;; esac
[[ $(get .tool_input.subagent_type) =~ [Rr]eview ]] || exit 0
[ -f "$(get .cwd)/$contract" ] || exit 0
! grep -qF -e "$contract" <<<"$(get .tool_input.prompt)" || exit 0
echo "[R:review-against-contract-not-plan] this review does not name $contract. Tell the reviewer to judge the change against it, and not against the plan that the change was written from." >&2
exit 2
