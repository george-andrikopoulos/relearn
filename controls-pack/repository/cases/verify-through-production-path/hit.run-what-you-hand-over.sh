# run: bash $HOOKS/run-what-you-hand-over.sh < in.json
# exit: 0
# says: Select-String '#login=' server.log   (powershell)
# The recurrence of 2026-12-01: the server ran from Bash, and the PowerShell commands never ran.
jq -cn '{type:"assistant",message:{content:[{type:"tool_use",name:"Bash",input:{command:"./server &"}}]}}' > log
jq -cn --arg t $'Start it with:\n\n```powershell\n.\\start.ps1 *>> server.log\nSelect-String \'#login=\' server.log\n```' '{type:"assistant",message:{content:[{type:"text",text:$t}]}}' >> log
jq -n '{stop_hook_active:false,transcript_path:"log"}' > in.json
