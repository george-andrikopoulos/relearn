# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: the first agent of this session
jq -n '{tool_name:"Agent",session_id:"first",tool_input:{prompt:"x"}}' > in.json
