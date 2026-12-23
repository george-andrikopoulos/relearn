use held_ffi::call::with_c_str;
pub fn escapes(text: &str) {
    drop(with_c_str(text, |p| p)); //~ E0277
}
pub fn is_stored(text: &str) {
    let mut kept = std::ptr::null();
    drop(with_c_str(text, |p| kept = p)); //~ E0277
}
