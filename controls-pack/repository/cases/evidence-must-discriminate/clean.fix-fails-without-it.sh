# run: bash $GATES/fix-fails-without-it.sh HEAD~1 bash tests/add.sh 2>/dev/null
echo 'echo $(($1 - $2))' > add.sh; commit one
echo 'echo $(($1 + $2))' > add.sh; mkdir tests; echo '[ "$(bash add.sh 5 2)" = 7 ]' > tests/add.sh; commit two
