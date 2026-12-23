# run: for f in ran told again; do bash $HOOKS/run-what-you-hand-over.sh < $f.json; done
say() { jq -cn --arg t "$2" '{type:"assistant",message:{content:[{type:"text",text:$t}]}}' >> $1; jq -n --arg l $1 --argjson a $3 '{stop_hook_active:$a,transcript_path:$l}' > ${1%.log}.json; }
b=$'```bash\nmake serve  # port 80\n```'
jq -cn '{type:"assistant",message:{content:[{type:"tool_use",name:"Bash",input:{command:"cd app && make serve"}}]}}' > ran.log
say ran.log "Run it: "$'\n'"$b" false
say told.log "$b"$'\n'"It is untested: it needs your key." false
say again.log "$b" true
