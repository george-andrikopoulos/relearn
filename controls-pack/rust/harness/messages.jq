# cargo's messages to "path line code". A lint on a banned call has to give the reason of the case's own rule.
def here: if (.file_name | test("cases[/\\\\]cases")) then . elif .expansion then .expansion.span | here else empty end;
select(.reason == "compiler-message") | .message
| (.message + " " + ([.children[].message] | join(" "))) as $text | (.code.code // "error" | if . == "E0133" and ($text | test("unsafe_op_in_unsafe_fn|unsafe-op-in-unsafe-fn")) then "unsafe_op_in_unsafe_fn" else . end) as $code
| ([.spans[] | select(.is_primary) | here][0]) as $at | select($at)
| ($at.file_name | gsub("\\\\"; "/") | sub("^.*cases/cases/"; "cases/")) as $file | ($file | split("/")[1]) as $tag
| "\($file) \($at.line_start) \($code)" + (if ($code | test("disallowed")) and ($text | contains("R:" + $tag + " ") | not) then "[for-another-rule]" else "" end)
