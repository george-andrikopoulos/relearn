# run: bash $GATES/doc-command-exists.sh CLAUDE.md
# says: the command needs make `bundle`
printf 'build:\n\techo\n' > Makefile; printf '## Build\n\n```\nmake bundle\n```\n' > CLAUDE.md; commit one
