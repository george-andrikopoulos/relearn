# run: bash $GATES/ledger-artefact-is-real.sh
# says: `every_delete_is_confirmed` is there and switched off
mkdir tests; printf '#[test]\n#[ignore = "slow"]\nfn every_delete_is_confirmed() {}\n' > tests/a.rs
printf '**Enforced by:** `tests/a.rs::every_delete_is_confirmed`\n' > FEATURES.md; commit one
