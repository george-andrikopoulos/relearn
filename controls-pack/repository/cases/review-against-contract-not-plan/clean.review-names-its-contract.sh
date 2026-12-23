# run: bash $HOOKS/review-names-its-contract.sh < in.json
echo x > FEATURES.md
jq -n --arg d "$PWD" '{tool_name:"Agent",cwd:$d,tool_input:{subagent_type:"rust-reviewer",prompt:"Judge the diff against FEATURES.md"}}' > in.json
