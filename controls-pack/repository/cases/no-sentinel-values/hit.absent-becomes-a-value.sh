# run: ast-grep scan --config $PACK/ast-grep/sgconfig.yml --filter "^absent-becomes" .
# says: error[absent-becomes-a-value-rust]
# The incident of 2026-07-16: a stopped service got the age zero, and the gate read "too young".
echo "fn age(s: State) -> Age { match s { State::Stopped => ServiceAge::zero(), State::Running(a) => a } }" > a.rs
