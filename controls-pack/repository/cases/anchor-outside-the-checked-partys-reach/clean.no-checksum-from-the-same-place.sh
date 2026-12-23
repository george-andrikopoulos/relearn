# run: bash $GATES/added-line-patterns.sh
printf 'curl -fLO https://example.invalid/tool.tgz\necho "$pinned  tool.tgz" | sha256sum -c\n' > install.sh; commit one
