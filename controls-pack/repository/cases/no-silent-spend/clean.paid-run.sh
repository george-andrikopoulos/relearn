# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'bash scripts/probe-run.sh --dry-run --model x' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
