# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'kubectl --context dev apply -f x.yaml && kubectl get pods' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
