# run: bash $GATES/doc-names-a-gone-path.sh . README.md
# says: `hooks/a.sh` is gone from this repository
mkdir hooks; echo x > hooks/a.sh; echo 'Run `hooks/a.sh`.' > README.md; commit one
mkdir hooks/new; git mv hooks/a.sh hooks/new/a.sh; commit two
