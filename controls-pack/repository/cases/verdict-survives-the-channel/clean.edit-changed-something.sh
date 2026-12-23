# run: bash $HOOKS/edit-changed-something.sh < pre.json && sed -i 's/one/new/' a.txt && bash $HOOKS/edit-changed-something.sh < post.json
echo one > a.txt
for e in Pre Post; do jq -n --arg e "${e}ToolUse" '{hook_event_name:$e,tool_name:"Bash",tool_use_id:"t1",tool_input:{command:"sed -i \"s/one/new/\" a.txt"}}' > "$(tr PO po <<<$e).json"; done
