# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: can make a repository public
jq -n --arg c 'gh api user/repos -f name=demo' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
