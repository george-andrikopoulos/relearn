# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: Name it with --context
jq -n --arg c 'kubectl apply -f x.yaml' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
