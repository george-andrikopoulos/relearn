# run: bash $GATES/dependency-has-a-reason.sh HEAD~1
printf '[dependencies]\nold = "1"\n' > Cargo.toml; printf 'module x\n\nrequire (\n\ta.org/b v1.0.0\n)\n' > go.mod
printf '[project]\nname = "p"\ndependencies = [\n  "httpx>=0.27",\n]\n' > pyproject.toml; echo x > ARCHITECTURE.md; commit one
printf '[dependencies]\nold = "1"\nserde = "1"\n' > Cargo.toml; printf 'module x\n\nrequire (\n\ta.org/b v1.1.0\n\tc.org/d v1.0.0 // indirect\n)\n' > go.mod
printf '[project]\nname = "p"\ndependencies = [\n  "httpx>=0.28",\n]\n' > pyproject.toml
echo '| Dependency: `serde` | reads the wire format; writing it by hand was refused, it had two bugs |' > ARCHITECTURE.md; commit two
