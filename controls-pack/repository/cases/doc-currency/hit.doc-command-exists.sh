# run: bash $GATES/doc-command-exists.sh
# says: the command needs file `scripts/smoke.sh`
printf 'Test it:\n\n```bash\nbash scripts/smoke.sh --all\n```\n' > README.md; commit one
