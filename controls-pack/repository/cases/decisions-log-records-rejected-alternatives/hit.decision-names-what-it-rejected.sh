# run: bash $GATES/decision-names-what-it-rejected.sh HEAD~1
# says: ARCHITECTURE.md:4: the decision names nothing that was rejected
printf '| Date | Decision | Why | Rejected alternative |\n|---|---|---|---|\n| 1 | old | why | - |\n' > ARCHITECTURE.md; commit one
echo '| 2 | SQLite | one file | none |' >> ARCHITECTURE.md; commit two
