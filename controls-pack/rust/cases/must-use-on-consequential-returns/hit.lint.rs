pub struct Status(bool);
pub fn publish() -> Status { //~ clippy::must_use_candidate
    Status(false)
}
pub fn caller(seen: &mut Vec<u8>) {
    publish(); //~ unused_results
    held::shapes::charge(); //~ unused_must_use
    let _ = std::fs::exists("x"); //~ clippy::let_underscore_must_use clippy::let_underscore_untyped
    seen.push(1);
}
