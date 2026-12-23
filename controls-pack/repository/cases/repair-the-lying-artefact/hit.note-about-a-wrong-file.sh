# run: bash $HOOKS/note-about-a-wrong-file.sh < in.json
# exit: 0
# says: this note says that ~/.claude/CLAUDE.md is wrong
# The recurrence of 2026-10-24: a memory of one project, about a file that every session loads.
jq -n --arg c $'He works in Zed. The global `~/.claude/CLAUDE.md` is stale\nfor this machine.' '{session_id:"a",tool_name:"Write",tool_input:{file_path:"memory/editor.md",content:$c}}' > in.json
