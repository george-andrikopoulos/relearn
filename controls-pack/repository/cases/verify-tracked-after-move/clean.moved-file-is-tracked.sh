# run: bash $GATES/moved-file-is-tracked.sh HEAD~1
mkdir hooks; printf 'one\ntwo\n' > hooks/a.sh; echo x > hooks/b.sh; echo '/out/' > .gitignore; commit one
mkdir hooks/new out; mv hooks/a.sh hooks/new/a.sh; rm hooks/b.sh; echo other > out/b.sh; commit two
