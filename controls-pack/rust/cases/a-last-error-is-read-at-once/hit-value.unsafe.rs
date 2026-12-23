use held_ffi::{call::MinusOneFails, os_call};
/// # Errors
/// It takes a call and not a value from earlier.
pub fn late(answer: i32) -> std::io::Result<i32> {
    os_call!(MinusOneFails, answer) //~ error
}
