# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'gh repo create demo --private --source=.' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
