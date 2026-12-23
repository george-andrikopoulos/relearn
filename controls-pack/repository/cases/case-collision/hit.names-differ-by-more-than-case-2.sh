# run: bash $GATES/names-differ-by-more-than-case.sh
# says: are one name on some file systems
b=$(echo x | git hash-object -w --stdin); git config core.precomposeunicode false
printf "100644 $b\tcaf\303\251.txt\n100644 $b\tcafe\314\201.txt\n" | git update-index --index-info
