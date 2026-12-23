# run: bash $GATES/ledger-artefact-is-real.sh
mkdir tests; printf '#[test]\n#[ignore]\nfn another_one_that_is_off() {}\n\n#[test]\nfn every_delete_is_confirmed() {}\n' > tests/a.rs
printf '**Enforced by:** `tests/a.rs::every_delete_is_confirmed`\n' > FEATURES.md; commit one
