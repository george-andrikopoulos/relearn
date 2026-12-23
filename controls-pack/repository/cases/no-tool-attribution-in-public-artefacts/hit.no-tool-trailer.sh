# run: bash $GATES/no-tool-trailer.sh HEAD~1
# says: credits a tool: trailer
commit one; commit $'two\n\nCo-Authored-By: Claude <x@example.invalid>' # allow:attribution, the case itself
