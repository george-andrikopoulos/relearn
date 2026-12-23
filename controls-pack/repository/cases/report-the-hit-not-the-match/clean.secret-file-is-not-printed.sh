# run: bash $HOOKS/secret-file-is-not-printed.sh < in.json && bash $HOOKS/secret-file-is-not-printed.sh < count.json
printf 'token: ${{ secrets.GITHUB_TOKEN }}\ntoken_url: https://example.invalid/oauth2/v2/token\nmax_token_count: 128000\n' > ci.yml
v=$(printf 'a1%.0s' {1..12}); echo "TOKEN=$v" > app.env
jq -n '{tool_name:"Bash",tool_input:{command:"cat ci.yml | head"}}' > in.json
jq -n '{tool_name:"Bash",tool_input:{command:"grep -c TOKEN app.env"}}' > count.json
