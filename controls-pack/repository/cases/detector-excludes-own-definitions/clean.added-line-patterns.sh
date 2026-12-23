# run: bash pack/gates/added-line-patterns.sh
mkdir -p pack; cp -r "$GATES" pack/gates; echo '// Keep in sync with x' > pack/example.rs; commit one
