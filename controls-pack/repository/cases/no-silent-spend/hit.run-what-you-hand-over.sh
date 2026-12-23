# run: bash $HOOKS/run-what-you-hand-over.sh < in.json
# exit: 0
# says: you leave this check to the person: \"worth a one-line check before your next push\"
# The recurrence of 2026-09-16.
jq -cn '{type:"assistant",message:{content:[{type:"text",text:"If core.hooksPath is not set, the gate is off -- worth a one-line check before your next push."}]}}' > log
jq -n '{stop_hook_active:false,transcript_path:"log"}' > in.json
