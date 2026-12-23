# run: bash $GATES/env-read-is-wired.sh . src/ run.sh
# says: OPTIONS_FILE: read in src/, set by none of the wiring files
mkdir src; echo 'let f = env::var("OPTIONS_FILE");' > src/main.rs; echo 'exec app' > run.sh; commit one
