# run: OWN_WORK=$PWD/mine bash $HOOKS/search-own-work.sh < in.json
# exit: 0
# says: these projects of yours have the same words
mkdir -p mine/mesh-guard mine/notes; echo '# A watchdog for the mesh' > mine/mesh-guard/README.md
jq -n '{tool_name:"Bash",tool_input:{command:"cargo new --bin service-watchdog"}}' > in.json
