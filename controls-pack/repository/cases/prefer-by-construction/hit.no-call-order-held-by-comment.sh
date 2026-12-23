# run: bash $GATES/added-line-patterns.sh
# says: no-call-order-held-by-comment [R:prefer-by-construction]
printf '/// Must be called before every push.\nfn sent(&mut self) {}\n' > a.rs; commit one
