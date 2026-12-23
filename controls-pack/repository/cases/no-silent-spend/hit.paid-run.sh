# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: this spends money
jq -n --arg c 'bash scripts/probe-run.sh --model x --samples 5' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
