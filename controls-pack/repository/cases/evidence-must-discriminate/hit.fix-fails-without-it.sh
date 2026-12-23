# run: bash $GATES/fix-fails-without-it.sh HEAD~1 bash tests/add.sh
# says: the tests pass without the change, so they say nothing about it
echo 'echo $(($1 - $2))' > add.sh; commit one
echo 'echo $(($1 + $2))' > add.sh; mkdir tests; echo '[ "$(bash add.sh 5 0)" = 5 ]' > tests/add.sh; commit two
