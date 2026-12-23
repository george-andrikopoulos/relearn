# run: bash $GATES/list-is-the-whole-folder.sh
# says: README.md:3: lists 7 of the 8 files rules/*.md, and not rule-h
mkdir rules; for x in a b c d e f g h; do echo : > rules/rule-$x.md; done
{ echo '# Rules'; echo; for x in a b c d e f g; do echo "- \`rule-$x\`: what $x says"; done; } > README.md; commit one
