pub fn read(p: *const u8) -> u8 {
    // SAFETY: wrong, a safe caller can pass any pointer.
    unsafe { *p } //~ clippy::not_unsafe_ptr_arg_deref
}
