# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: "permissionDecision": "deny"
jq -n --arg c 'cd x && gh repo create demo --source=.' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
