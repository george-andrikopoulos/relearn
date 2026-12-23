# run: bash $GATES/signal-names-its-reader.sh
# says: .github/workflows/ci.yml:5: it goes on when this check fails, and names no reader: mypy
mkdir -p .github/workflows; printf 'jobs:\n  a:\n    steps:\n      - name: types\n        continue-on-error: true\n        run: mypy src\n      - run: make\n' > .github/workflows/ci.yml; commit one
