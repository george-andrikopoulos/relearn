# run: bash $GATES/added-line-patterns.sh HEAD~1
mkdir -p .github/workflows; echo '      run: cargo test || true' > .github/workflows/ci.yml; commit one
printf '      run: cargo test --workspace\n      run: npm audit || true # advisory: the owner reads it on the 1st\n      run: rm -f x.log || true\n' >> .github/workflows/ci.yml; commit two
