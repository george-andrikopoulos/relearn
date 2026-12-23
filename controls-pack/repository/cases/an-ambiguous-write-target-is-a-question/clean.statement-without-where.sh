# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'psql app -c "DELETE FROM orders WHERE id = 4;"' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
