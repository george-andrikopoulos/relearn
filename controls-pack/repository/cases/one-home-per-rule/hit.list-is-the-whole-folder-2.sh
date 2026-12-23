# run: bash $GATES/list-is-the-whole-folder.sh ../library/rules
# says: mine.sh:2: lists 6 of the 20 files ../library/rules/*.md
# The incident of 2026-09-19: the list and the folder were in two repositories.
mkdir -p ../library/rules; for x in $(seq 10 29); do echo : > ../library/rules/rule-$x.md; done
{ echo 'known="'; for x in 10 11 12 13 14 15; do echo "R:rule-$x"; done; echo '"'; } > mine.sh; commit one
