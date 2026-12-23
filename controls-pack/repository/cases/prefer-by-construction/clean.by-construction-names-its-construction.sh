# run: bash $GATES/added-line-patterns.sh
printf '/// One number per action by construction, held-by: send(), the only fn that can push.\nfn send(&self) {}\n' > a.rs; commit one
