# run: bash $GATES/glob-misses-a-subfolder.sh
mkdir -p hooks/relearn docs/old scripts; for f in hooks/a.sh hooks/relearn/b.sh docs/a.md docs/old/b.md; do echo : > $f; done
printf 'for h in hooks/*.sh hooks/relearn/*.sh; do bash "$h"; done\n# top-level-only: docs/old is an archive\nls docs/*.md\n# hooks/*.sh in a comment\n' > scripts/verify-deploy.sh; commit one
