# run: bash $GATES/closed-item-names-its-artefact.sh HEAD~1
# says: closed, and names nothing that is here: import the old rows (`src/import.rs`)
echo '- [ ] import the old rows' > TODO.md; commit one; echo '- [x] import the old rows (`src/import.rs`)' > TODO.md; commit two
