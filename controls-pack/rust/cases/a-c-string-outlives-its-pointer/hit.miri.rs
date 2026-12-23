//! fails: Undefined Behavior
#![allow(dangling_pointers_from_temporaries)]
use std::ffi::{CStr, CString};
#[test]
fn the_text_is_there() {
    let p = CString::new("abc").unwrap().as_ptr();
    assert_eq!(unsafe { CStr::from_ptr(p) }.to_bytes().len(), 3);
}
