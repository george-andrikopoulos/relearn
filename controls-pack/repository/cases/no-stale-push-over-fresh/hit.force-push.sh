# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: "permissionDecision": "ask"
jq -n --arg c 'git add -A && git push --force origin main' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
