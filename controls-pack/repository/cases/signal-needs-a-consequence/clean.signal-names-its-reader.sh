# run: bash $GATES/signal-names-its-reader.sh
mkdir -p hooks .github/workflows; echo '{"hooks":{"PreToolUse":[{"hooks":[{"command":"bash ~/.claude/hooks/no.sh"},{"command":"bash ~/.claude/hooks/count.sh"}]}]}}' > settings.json
echo 'exit 2' > hooks/no.sh; echo '# reader: none, it feeds the quarterly review' > hooks/count.sh
printf 'jobs:\n  a:\n    steps:\n      - run: mypy src\n      - continue-on-error: true\n        run: rm -rf cache\n      - continue-on-error: true # reader: the release manager, before a release\n        run: pytest nightly\n' > .github/workflows/ci.yml; commit one
