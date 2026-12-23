# run: bash $GATES/closed-item-names-its-artefact.sh HEAD~1
echo '- [x] an old one' > TODO.md; commit one; mkdir src; echo 'fn import_rows() {}' > src/import.rs
printf -- '- [x] an old one\n- [x] import (`src/import.rs::import_rows`)\n- [x] rows (`import_rows`)\n- [ ] next\n' > TODO.md; commit two
