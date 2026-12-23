//! fails: Undefined Behavior
//! rustc reports a null that it can see. This one comes back from a call, as it does from C.
struct Answer {
    pointer: *const u8,
    length: usize,
}
#[inline(never)]
fn nothing_found() -> Answer {
    Answer { pointer: std::ptr::null(), length: 0 }
}
#[test]
fn null_with_length_zero() {
    let answer = nothing_found();
    assert!(unsafe { std::slice::from_raw_parts(answer.pointer, answer.length) }.is_empty());
}
