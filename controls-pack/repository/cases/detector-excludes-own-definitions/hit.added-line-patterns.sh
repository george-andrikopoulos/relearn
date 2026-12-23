# run: bash $GATES/added-line-patterns.sh
# says: other/example.rs:1:// Keep in sync
mkdir other; echo '// Keep in sync with x' > other/example.rs; commit one
