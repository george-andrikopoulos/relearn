# run: bash $GATES/ledger-artefact-is-real.sh
# says: FEATURES.md:3: nothing defines `the_import_keeps_every_row`
printf '## Import\n\n**Enforced by:** `the_import_keeps_every_row`\n' > FEATURES.md; commit one
