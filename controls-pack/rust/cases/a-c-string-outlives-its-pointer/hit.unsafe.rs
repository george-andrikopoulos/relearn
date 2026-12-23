use std::ffi::{CString, c_char};
unsafe extern "C" { fn puts(text: *const c_char) -> i32; }
#[must_use]
pub fn dangles(text: &str) -> *const c_char {
    CString::new(text).unwrap_or_default().as_ptr() //~ clippy::disallowed_methods dangling_pointers_from_temporaries
}
pub fn no_nul(text: &str) -> i32 {
    let p = text.as_ptr().cast(); //~ clippy::disallowed_methods
    // SAFETY: wrong, there is no NUL at the end.
    unsafe { puts(p) }
}
