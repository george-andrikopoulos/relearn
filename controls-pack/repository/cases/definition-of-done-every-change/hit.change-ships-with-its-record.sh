# run: bash $GATES/change-ships-with-its-record.sh HEAD~1
# says: changes source without a test and a standing document
echo a > a.rs; commit 'feat: one'; echo b > a.rs; commit 'fix(core): two'
