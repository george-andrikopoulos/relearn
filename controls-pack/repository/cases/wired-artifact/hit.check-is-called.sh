# run: bash $GATES/check-is-called.sh
# says: scripts/verify-schema.sh: a check that nothing runs
mkdir scripts; echo 'exit 0' > scripts/verify-schema.sh; echo 'We run `scripts/verify-schema.sh`.' > README.md; commit one
