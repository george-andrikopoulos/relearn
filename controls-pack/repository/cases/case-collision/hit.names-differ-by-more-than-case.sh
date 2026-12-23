# run: bash $GATES/names-differ-by-more-than-case.sh
# says: Docs and docs are one name on some file systems
b=$(echo x | git hash-object -w --stdin); git update-index --add --cacheinfo "100644,$b,Docs/a.md" --cacheinfo "100644,$b,docs/b.md"
