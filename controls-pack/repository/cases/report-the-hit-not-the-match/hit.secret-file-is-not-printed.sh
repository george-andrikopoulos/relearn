# run: bash $HOOKS/secret-file-is-not-printed.sh < in.json
# exit: 2
# says: line 2: 24 characters
v=$(printf 'a1%.0s' {1..12}); printf '<service>\n  <env name="API_TOKEN" value="%s"/>\n</service>\n' "$v" > svc.xml
jq -n '{tool_name:"Bash",tool_input:{command:"cat svc.xml"}}' > in.json
