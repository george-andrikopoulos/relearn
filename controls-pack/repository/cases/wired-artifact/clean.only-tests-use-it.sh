# run: bash $GATES/only-tests-use-it.sh
mkdir -p src; printf 'pub struct Signal(u8);\n#[cfg(test)]\nmod tests {\n    use super::*;\n    fn works() { Signal(0); }\n}\npub fn late() { helper(); }\nfn helper() {}\n// unwired: the HTTP server, in 0.5\npub struct Chunk;\n#[cfg(test)]\nmod more {\n    fn c() { super::Chunk; }\n}\n' > src/signal.rs
printf 'mod signal;\nuse signal::{Signal, late};\nfn main() { run(Signal(1)); late(); }\n' > src/main.rs; commit one
