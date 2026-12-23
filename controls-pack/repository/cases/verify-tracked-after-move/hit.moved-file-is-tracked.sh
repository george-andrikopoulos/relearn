# run: bash $GATES/moved-file-is-tracked.sh HEAD~1
# says: hooks/a.sh: now at hooks/new/a.sh, which git ignores
mkdir hooks; printf 'one\ntwo\nthree\n' > hooks/a.sh; printf '/*\n!/hooks/\n/hooks/*\n!/hooks/*.sh\n!/.gitignore\n' > .gitignore; commit one
mkdir hooks/new; mv hooks/a.sh hooks/new/a.sh; commit two
