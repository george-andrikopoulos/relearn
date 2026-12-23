# run: bash $GATES/list-is-the-whole-folder.sh
mkdir rules; for x in a b c d e f g h; do echo : > rules/rule-$x.md; done
{ for x in a b c d e f g h; do echo "- rule-$x"; done; } > README.md
{ echo '# partial-list: the ones for a beginner'; for x in a b c d e f; do echo "- rule-$x"; done; } > START.md; commit one
