# run: bash $GATES/added-line-patterns.sh
# says: no-pair-held-by-comment [R:prefer-by-construction]
echo '// Keep in sync with the struct in aead.h.' > a.rs; commit one
