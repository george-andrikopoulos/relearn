use held_ffi::call::with_c_str;
use std::ffi::{NulError, c_char};
unsafe extern "C" { fn puts(text: *const c_char) -> i32; }
/// # Errors
/// When there is a NUL inside.
pub fn print(text: &str) -> Result<i32, NulError> {
    // SAFETY: with_c_str gives a pointer to text that ends in a NUL and outlives the call; puts does not keep it.
    with_c_str(text, |p| unsafe { puts(p) })
}
