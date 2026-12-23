# run: for f in fixed owner todo; do bash $HOOKS/note-about-a-wrong-file.sh < $f.json; done
note() { jq -n --arg p "$2" --arg c "$3" '{session_id:"b",transcript_path:"log",tool_name:"Write",tool_input:{file_path:$p,content:$c}}' > $1.json; }
jq -cn '{type:"assistant",message:{content:[{type:"tool_use",name:"Edit",input:{file_path:"C:\\home\\CLAUDE.md"}}]}}' > log
note fixed memory/a.md 'What CLAUDE.md said about the editor is wrong: it is Zed.'
note owner memory/a.md 'vendor/README.md is outdated. owner: the vendor, told today'
note todo TODO.md 'docs/a.md is outdated.'
