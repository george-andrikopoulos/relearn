# run: bash $GATES/dependency-has-a-reason.sh HEAD~1
# says: package.json: adds left-pad, and its decision gives no reason
printf '{\n  "dependencies": {\n  }\n}\n' > package.json; echo x > ARCHITECTURE.md; commit one
printf '{\n  "dependencies": {\n    "left-pad": "^1"\n  }\n}\n' > package.json; echo 'Uses `left-pad`.' > ARCHITECTURE.md; commit two
