# run: bash $HOOKS/run-what-you-hand-over.sh < in.json
jq -cn '{type:"assistant",message:{content:[{type:"text",text:"core.hooksPath is set, so the gate runs on every push."}]}}' > log
jq -n '{stop_hook_active:false,transcript_path:"log"}' > in.json
