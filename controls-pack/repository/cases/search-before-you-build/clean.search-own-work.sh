# run: OWN_WORK=$PWD/mine bash $HOOKS/search-own-work.sh < in.json
mkdir -p mine/notes; echo '# Notes' > mine/notes/README.md
jq -n '{tool_name:"Bash",tool_input:{command:"cargo new --bin service-watchdog"}}' > in.json
