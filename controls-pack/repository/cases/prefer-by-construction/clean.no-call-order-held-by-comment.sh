# run: bash $GATES/added-line-patterns.sh
printf '/// Must be called before push; held-by: push takes the Sent that only this returns.\nfn sent(&mut self) -> Sent {}\n/// Numbers and records in one step.\nfn send() {}\n' > a.rs; commit one
