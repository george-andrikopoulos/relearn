# run: bash $GATES/change-ships-with-its-record.sh HEAD~4
echo a > a.rs; commit 'feat: one'
echo b > a.rs; mkdir tests; echo t > tests/a.rs; echo x > FEATURES.md; commit 'fix(core): two'
echo c > a.rs; commit 'refactor: three'
echo d > a.rs; commit $'fix: four\n\nNot-recorded: the log text only'
echo e > b.md; commit 'fix: five'
