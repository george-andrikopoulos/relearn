# run: bash $GATES/glob-misses-a-subfolder.sh
# says: hooks/*.sh leaves out 1 tracked file(s) below it, such as hooks/relearn/b.sh
# The recurrence of 2026-11-01: a move into a subfolder, and no edit to the check.
mkdir -p hooks/relearn scripts; echo : > hooks/a.sh; echo : > hooks/relearn/b.sh
printf 'n=0\nfor h in hooks/*.sh; do n=$((n + 1)); done\necho "all $n hooks"\n' > scripts/verify-deploy.sh; commit one
