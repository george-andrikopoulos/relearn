# run: bash $HOOKS/review-names-its-contract.sh < in.json
# exit: 2
# says: this review does not name FEATURES.md
echo x > FEATURES.md
jq -n --arg d "$PWD" '{tool_name:"Agent",cwd:$d,tool_input:{subagent_type:"rust-reviewer",prompt:"Review the diff against docs/plan.md"}}' > in.json
