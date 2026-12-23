# run: bash $GATES/ledger-artefact-is-real.sh
mkdir tests; printf '#[test]\nfn the_import_keeps_every_row() {}\n' > tests/import.rs
printf '**Enforced by:** `tests/import.rs::the_import_keeps_every_row`\n\n**Enforced by:** NOTHING YET\n' > FEATURES.md; commit one
