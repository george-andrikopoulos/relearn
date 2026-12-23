# run: bash $GATES/dependency-has-a-reason.sh HEAD~1
# says: Cargo.toml: adds serde, and no decision names it
printf '[package]\nname = "x"\n[dependencies]\n' > Cargo.toml; echo x > ARCHITECTURE.md; commit one
echo 'serde = "1"' >> Cargo.toml; commit two
