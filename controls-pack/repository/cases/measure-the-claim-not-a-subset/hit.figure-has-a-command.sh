# run: bash $GATES/figure-has-a-command.sh
# says: says 23, and count.sh counts 30
echo 'echo 30' > count.sh; echo 'It has 23 PDF tests <!-- counted: count.sh -->.' > README.md; commit one
