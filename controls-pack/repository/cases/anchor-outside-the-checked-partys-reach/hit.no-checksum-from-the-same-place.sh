# run: bash $GATES/added-line-patterns.sh
# says: no-checksum-from-the-same-place [R:anchor-outside-the-checked-partys-reach]
printf 'curl -fLO https://example.invalid/tool.tgz\ncurl -fL https://example.invalid/tool.tgz.sha256 | sha256sum -c\n' > install.sh; commit one
