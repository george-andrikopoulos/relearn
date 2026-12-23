# run: bash $GATES/doc-names-a-gone-path.sh . README.md
mkdir hooks; echo x > hooks/a.sh; echo 'Run `hooks/a.sh`. See `other/never-here.sh`.' > README.md; commit one
mkdir hooks/new; git mv hooks/a.sh hooks/new/a.sh; echo 'Run `hooks/new/a.sh` (was: `hooks/a.sh`).' > README.md; commit two
