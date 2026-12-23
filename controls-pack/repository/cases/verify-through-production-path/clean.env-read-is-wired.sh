# run: bash $GATES/env-read-is-wired.sh . src/ run.sh
mkdir src; echo 'let c = env::var("ALLOWED_CIDRS");' > src/main.rs; echo 'export ALLOWED_CIDRS=x; exec app' > run.sh; commit one
