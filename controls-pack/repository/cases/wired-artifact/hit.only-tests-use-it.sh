# run: bash $GATES/only-tests-use-it.sh
# says: src/signal.rs:1: only tests use BackpressureSignal
# The incident of 2026-07-20: a type with its own green tests, used by nothing.
mkdir -p src tests; printf 'pub struct BackpressureSignal(u8);\nimpl BackpressureSignal {\n    pub fn new() -> BackpressureSignal { BackpressureSignal(0) }\n}\n#[cfg(test)]\nmod tests {\n    use super::*;\n    #[test]\n    fn works() { BackpressureSignal::new(); }\n}\n' > src/signal.rs
printf 'pub mod signal;\npub use signal::BackpressureSignal;\n' > src/lib.rs; commit one
