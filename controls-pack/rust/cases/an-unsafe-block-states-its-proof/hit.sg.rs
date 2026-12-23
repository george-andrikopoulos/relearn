fn a(p: *const u8) -> u8 {
    // SAFETY:
    unsafe { *p } //^ safety-without-a-reason
}
fn b(p: *const u8) -> u8 {
    // SAFETY: this is safe.
    unsafe { *p } //^ safety-without-a-reason
}
