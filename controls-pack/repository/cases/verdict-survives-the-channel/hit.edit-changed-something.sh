# run: bash $HOOKS/edit-changed-something.sh < pre.json && sed -i 's/absent/new/' a.txt && bash $HOOKS/edit-changed-something.sh < post.json
# exit: 2
# says: the edit exited 0 and changed nothing in:
printf 'one\r\ntwo\r\n' > a.txt
for e in Pre Post; do jq -n --arg e "${e}ToolUse" '{hook_event_name:$e,tool_name:"Bash",tool_use_id:"t1",tool_input:{command:"cd . && sed -i \"s/absent/new/\" a.txt; cargo test"}}' > "$(tr PO po <<<$e).json"; done
