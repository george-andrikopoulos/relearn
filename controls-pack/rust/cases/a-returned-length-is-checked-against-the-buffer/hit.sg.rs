// After neqo 7623675 and git2-rs 262be4b: C answers null and 0 for "nothing", and this is then undefined behaviour.
fn content(raw: &Raw) -> &[u8] {
    unsafe { std::slice::from_raw_parts(raw.ptr as *const u8, raw.len) } //~ slice-from-a-foreign-pointer
}
fn words<'a>(bytes: &'a [u8]) -> &'a mut [u32] {
    unsafe { slice::from_raw_parts_mut(bytes.as_ptr() as *mut u32, bytes.len() / 4) } //~ slice-from-a-foreign-pointer
}
