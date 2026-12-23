# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: changes every row of the table
jq -n --arg c 'psql app -c "DELETE FROM orders;"' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
