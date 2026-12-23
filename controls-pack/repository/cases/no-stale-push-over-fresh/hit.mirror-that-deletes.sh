# run: bash $HOOKS/ask-before.sh < in.json
# exit: 0
# says: Which side is the newer one?
jq -n --arg c 'rsync -a --delete build/ host:/srv/' '{tool_name:"Bash",session_id:"s",tool_input:{command:$c}}' > in.json
