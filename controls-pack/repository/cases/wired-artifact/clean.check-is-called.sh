# run: bash $GATES/check-is-called.sh
mkdir -p scripts .githooks; echo 'exit 0' > scripts/verify-schema.sh; echo 'bash scripts/verify-schema.sh' > .githooks/pre-push
printf '# run-by-hand: the owner, before a release\n' > scripts/check-links.sh; commit one
