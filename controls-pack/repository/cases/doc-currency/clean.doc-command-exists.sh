# run: bash $GATES/doc-command-exists.sh
mkdir scripts; echo x > scripts/smoke.sh; printf 'build:\n\techo\n' > Makefile
printf '{ "scripts": { "dev": "vite" } }\n' > package.json
printf '```bash\nbash scripts/smoke.sh --all\nmake build\nnpm run dev\ngit clone x; cd x\nbash elsewhere.sh\n```\n' > README.md; commit one
