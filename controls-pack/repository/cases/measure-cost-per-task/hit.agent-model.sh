# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: [R:measure-cost-per-task] this agent gets a model of its own
jq -n '{session_id:"m",tool_name:"Agent",tool_input:{prompt:"x",model:"haiku"}}' > in.json
