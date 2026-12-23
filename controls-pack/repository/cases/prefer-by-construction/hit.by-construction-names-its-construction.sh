# run: bash $GATES/added-line-patterns.sh
# says: by-construction-names-its-construction [R:prefer-by-construction]
# The recurrence of 2026-09-26: twenty call sites kept the pair, and the comment called it construction.
printf '/// One number per outbound action, by construction.\nfn is_outbound(&self) -> bool { true }\n' > a.rs; commit one
