use std::ffi::CStr;
#[test]
fn the_text_is_there() {
    assert_eq!(held_ffi::call::with_c_str("abc", |p| unsafe { CStr::from_ptr(p) }.to_bytes().len()), Ok(3));
    assert!(held_ffi::call::with_c_str("ok\0.exe", |_| ()).is_err());
}
