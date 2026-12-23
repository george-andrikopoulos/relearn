# run: bash $GATES/signal-names-its-reader.sh
# says: hooks/report.sh: this hook can refuse nothing, and names nobody who reads it
# The incident of 2026-09-19: a correct report at the top of every session, for five days.
mkdir hooks; echo '{"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"bash ~/.claude/hooks/report.sh"}]}]}}' > settings.json
printf '# never exit 2 here\necho "relearn cannot parse the rule library"\n' > hooks/report.sh; commit one
