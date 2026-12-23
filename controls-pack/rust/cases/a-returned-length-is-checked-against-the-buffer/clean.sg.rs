fn content(raw: &Raw) -> Option<&[u8]> {
    unsafe { held_ffi::lent::lent(raw.ptr as *const u8, raw.len) }
}
fn owned(p: *mut u8, len: usize, cap: usize) -> Vec<u8> { unsafe { Vec::from_raw_parts(p, len, cap) } }
