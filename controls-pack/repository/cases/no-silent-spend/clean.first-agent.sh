# run: bash $HOOKS/ask-before.sh < in.json > /dev/null; bash $HOOKS/ask-before.sh < in.json
jq -n '{tool_name:"Agent",session_id:"second",tool_input:{prompt:"x"}}' > in.json
