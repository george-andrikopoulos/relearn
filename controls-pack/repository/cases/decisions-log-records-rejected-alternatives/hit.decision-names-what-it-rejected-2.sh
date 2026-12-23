# run: bash $GATES/decision-names-what-it-rejected.sh HEAD~1
# says: docs/adr/0002-use-sqlite.md: says what was decided, and not what was rejected
mkdir -p docs/adr; echo x > a; commit one; printf '# Use SQLite\n\n## Decision\n\nWe use SQLite.\n' > docs/adr/0002-use-sqlite.md; commit two
