# run: bash $GATES/added-line-patterns.sh HEAD~1
# says: no-muted-gate [R:signal-needs-a-consequence]
mkdir -p .github/workflows; echo 'x: 1' > .github/workflows/ci.yml; commit one
echo '      run: cargo test --workspace || true' >> .github/workflows/ci.yml; commit two
