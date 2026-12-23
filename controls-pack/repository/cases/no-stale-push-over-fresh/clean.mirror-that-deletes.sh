# run: bash $HOOKS/ask-before.sh < in.json
jq -n --arg c 'rsync -a --delete --dry-run build/ host:/srv/' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
