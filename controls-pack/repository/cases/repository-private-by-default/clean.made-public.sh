# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'gh api user/repos -f name=demo -F private=true' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
