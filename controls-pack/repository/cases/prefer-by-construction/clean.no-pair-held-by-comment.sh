# run: bash $GATES/added-line-patterns.sh
printf '// Keep in sync with aead.h, held-by: tests/aead.rs::the_header_agrees\n// the synonyms must be updated if a separator changed\n' > a.rs; commit one
