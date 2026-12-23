# run: bash $GATES/decision-names-what-it-rejected.sh HEAD~1
mkdir -p docs/adr; printf '| Date | Decision | Why | Rejected alternative |\n|---|---|---|---|\n| 1 | old | why | - |\n' > ARCHITECTURE.md; commit one
echo '| 2 | SQLite | one file | Postgres: a second process to run |' >> ARCHITECTURE.md
printf '# Use SQLite\n\n## Considered options\n\n* Postgres: a second process\n' > docs/adr/0002-use-sqlite.md; commit two
