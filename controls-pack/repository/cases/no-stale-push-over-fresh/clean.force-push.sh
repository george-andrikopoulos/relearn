# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'git push --force-with-lease --force-if-includes; echo "never git push --force"' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
