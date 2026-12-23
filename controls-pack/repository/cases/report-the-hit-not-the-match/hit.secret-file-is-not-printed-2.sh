# run: bash $HOOKS/secret-file-is-not-printed.sh < in.json
# exit: 2
# says: line 2: 32 characters
v=$(printf 'a1%.0s' {1..16}); echo started > server.log; printf 'open http://localhost/#login=%s\n' "$v" | sed 's/./&\x00/g' >> server.log
jq -n '{tool_name:"Read",tool_input:{file_path:"server.log"}}' > in.json
