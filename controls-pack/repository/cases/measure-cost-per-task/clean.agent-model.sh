# run: bash $HOOKS/ask-before.sh < in.json | grep -F 'R:measure-cost-per-task' || true
jq -n '{session_id:"n",tool_name:"Agent",tool_input:{prompt:"use haiku"}}' > in.json
