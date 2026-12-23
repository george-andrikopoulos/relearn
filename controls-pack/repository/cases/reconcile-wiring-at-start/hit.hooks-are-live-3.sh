# run: bash $GATES/hooks-are-live.sh
# says: .claude/settings.json runs .claude/hooks/gone.sh, and it is not there
mkdir .claude; echo '{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"bash \"$CLAUDE_PROJECT_DIR\"/.claude/hooks/gone.sh"}]}]}}' > .claude/settings.json; commit one
