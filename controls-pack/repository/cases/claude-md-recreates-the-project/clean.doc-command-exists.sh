# run: bash $GATES/doc-command-exists.sh CLAUDE.md
printf 'build:\n\techo\n' > Makefile; printf '## Build\n\n```\nmake build\n```\n' > CLAUDE.md; commit one
