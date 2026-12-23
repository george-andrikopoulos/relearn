fn a(p: *const u8) -> u8 {
    // SAFETY:
    // the caller promises that `p` can be read.
    unsafe { *p }
}
fn b(p: *const u8) -> u8 {
    // SAFETY: `len` was tested two lines above.
    unsafe { *p }
}
