# run: bash $GATES/no-tool-trailer.sh HEAD~1
# says: credits a tool: line
commit one; commit $'two\n\nGenerated with [Claude Code]' # allow:attribution, the case itself
