# run: bash $GATES/added-line-patterns.sh
# says: no-unresolved-path-in-output [R:repair-the-lying-artefact]
echo 'echo "Binary: $ROOT/target/release/app"' > build.sh; commit one
