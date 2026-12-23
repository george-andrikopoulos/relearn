# run: bash $GATES/names-differ-by-more-than-case.sh
b=$(echo x | git hash-object -w --stdin); git update-index --add --cacheinfo "100644,$b,docs/a.md" --cacheinfo "100644,$b,docs/b.md"
